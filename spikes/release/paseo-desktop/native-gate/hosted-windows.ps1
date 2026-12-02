param(
    [Parameter(Mandatory)][string]$Inputs,
    [Parameter(Mandatory)][ValidatePattern('^[a-f0-9]{64}$')][string]$ManifestSha256
)
$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $false
$Inputs = (Resolve-Path $Inputs).Path
# A hosted image can advertise both CPython and the WindowsApps alias.
# Resolve one executable before constructing either native invocation.
$python = Get-Command python.exe -CommandType Application -All |
    Where-Object { $_.Path -notlike '*\Microsoft\WindowsApps\*' } |
    Select-Object -First 1 -ExpandProperty Path
if (-not $python) { throw 'The Windows fixture requires an installed Python executable.' }
& $python -I -B -c 'import sys; sys.exit(0 if sys.platform == "win32" and sys.version_info >= (3, 11) else 1)'
if ($LASTEXITCODE -ne 0) { throw 'The Windows fixture requires native Python 3.11 or newer.' }
$smoke = Join-Path $PSScriptRoot 'smoke.py'
$report = Join-Path $Inputs 'receipt.json'
$shortcutReport = Join-Path $Inputs 'shortcut-receipt.json'
$commonArguments = @('-B', $smoke, '--inputs', $Inputs,
    '--commit', $env:GITHUB_SHA, '--manifest-sha256', $ManifestSha256)
$arguments = $commonArguments + @('--report', $report, '--windows-launch', 'direct', '--suite', 'ordinary')

function Test-RouteReceipt([string]$Path, [string]$Route) {
    if (-not (Test-Path -LiteralPath $Path -PathType Leaf)) { return $false }
    if ((Get-Item -LiteralPath $Path).Length -gt 16384) { return $false }
    try {
        $data = Get-Content -LiteralPath $Path -Raw | ConvertFrom-Json -AsHashtable
        $checks = @('package_installed', 'windows_shortcut_target_verified', 'ordinary_process_launch',
                    'ordinary_authenticated_launch', 'ordinary_project_click')
        if ($Route -eq 'direct') {
            $expectedSuite = 'ordinary'
            $checks += 'portable_authenticated_launch'
        } else {
            $expectedSuite = 'full'
            $checks += @('cold_uri', 'warm_uri', 'ordinary_reopen')
        }
        return (
            $data.artifactCommit -ceq $env:GITHUB_SHA -and $data.manifestSha256 -ceq $ManifestSha256 -and
            $data.suite -ceq $expectedSuite -and $data.windowsRoute -ceq $Route -and $data.lifecyclePassed -eq $true -and
            $data.unauthenticatedClientRejected -eq $true -and $data.removed -eq $true -and
            $data.daemonCleaned -eq $true -and $data.desktopClosed -eq $true -and
            ($Route -eq 'shortcut' -or ($data.standardUserVerified -eq $true -and $data.passed -eq $true)) -and
            @($checks | Where-Object { -not $data.stages.Contains($_) }).Count -eq 0
        )
    } catch {
        return $false
    }
}

function Invoke-ShortcutFixture([bool]$Elevated) {
    $shortcutArguments = $commonArguments + @('--report', $shortcutReport, '--windows-launch', 'shortcut', '--suite', 'full')
    if ($Elevated) { $shortcutArguments += '--elevated-diagnostics' }
    & $python @shortcutArguments | Out-Host
    return ($LASTEXITCODE -eq 0 -and (Test-RouteReceipt $shortcutReport 'shortcut'))
}

$identity = [Security.Principal.WindowsIdentity]::GetCurrent()
$principal = [Security.Principal.WindowsPrincipal]::new($identity)
if (-not $principal.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)) {
    Write-Host 'Windows launcher Administrators membership is inactive.'
    & $python @arguments
    $directVerified = $LASTEXITCODE -eq 0 -and (Test-RouteReceipt $report 'direct')
    $shortcutVerified = Invoke-ShortcutFixture $false
    if (-not $directVerified -or -not $shortcutVerified) {
        throw 'The Windows direct and shortcut fixtures did not both pass.'
    }
    exit 0
}
Write-Host 'Windows launcher Administrators membership is active.'
# Exercise the real hosted desktop first. A restricted child's inability to
# clean an endpoint must not suppress the administrator click diagnostics.
$shortcutVerified = Invoke-ShortcutFixture $true

# Try an unelevated token in the current desktop login. The child and
# its receipt must both explicitly report success.
function Quote-PowerShell([string]$Value) { "'" + $Value.Replace("'", "''") + "'" }
$exitFile = Join-Path $Inputs 'restricted-exit.txt'
$trace = Join-Path $Inputs 'restricted-output.txt'
$run = '& ' + (Quote-PowerShell $python) + ' ' +
       (($arguments | ForEach-Object { Quote-PowerShell $_ }) -join ' ')
$script = '$fixtureExit = 1; try { ' + $run + ' *> ' + (Quote-PowerShell $trace) +
          '; if ($null -ne $LASTEXITCODE) { $fixtureExit = [int]$LASTEXITCODE } } catch { $fixtureExit = 1 }; ' +
          '[IO.File]::WriteAllText(' + (Quote-PowerShell $exitFile) + ', [string]$fixtureExit)'
$encoded = [Convert]::ToBase64String([Text.Encoding]::Unicode.GetBytes($script))
$nativeShell = Join-Path $env:SystemRoot 'System32/WindowsPowerShell/v1.0/powershell.exe'
$command = '"' + $nativeShell + '" -NoLogo -NoProfile -NonInteractive -EncodedCommand ' + $encoded
& "$env:SystemRoot/System32/runas.exe" /trustlevel:0x20000 $command *> $null
$launched = $LASTEXITCODE -eq 0
$directVerified = $false
if ($launched) {
    $deadline = [DateTime]::UtcNow.AddMinutes(6)
    while (-not (Test-Path -LiteralPath $exitFile)) {
        if ([DateTime]::UtcNow -ge $deadline) { throw 'The Basic User desktop fixture did not return.' }
        Start-Sleep -Milliseconds 300
    }
    $code = (Get-Content -LiteralPath $exitFile -Raw).Trim()
    if ($code -ceq '0' -and (Test-RouteReceipt $report 'direct')) {
        Write-Host 'Restricted Windows desktop fixture and required witnesses verified.'
        $directVerified = $true
    }
}
if (Test-Path -LiteralPath $trace) {
    Get-Content -LiteralPath $trace |
        Where-Object { $_ -match '^Native desktop package fixture failed: [A-Za-z_]{1,80}$' } |
        Select-Object -First 1 | Write-Host
}
if (-not $directVerified -or -not $shortcutVerified) {
    throw 'The Windows direct and shortcut fixtures did not both pass.'
}
exit 0
