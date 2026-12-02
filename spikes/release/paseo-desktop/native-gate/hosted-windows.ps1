param(
    [Parameter(Mandatory)][string]$Inputs,
    [Parameter(Mandatory)][ValidatePattern('^[a-f0-9]{64}$')][string]$ManifestSha256
)
$ErrorActionPreference = 'Stop'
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
$arguments = @('-B', $smoke, '--inputs', $Inputs, '--report', $report,
    '--commit', $env:GITHUB_SHA, '--manifest-sha256', $ManifestSha256, '--suite', 'ordinary')

function Test-OrdinaryReceipt {
    if (-not (Test-Path -LiteralPath $report -PathType Leaf)) { return $false }
    if ((Get-Item -LiteralPath $report).Length -gt 16384) { return $false }
    try {
        $data = Get-Content -LiteralPath $report -Raw | ConvertFrom-Json -AsHashtable
        $checks = @('package_installed', 'ordinary_process_launch', 'ordinary_authenticated_launch',
                    'ordinary_project_click', 'portable_authenticated_launch')
        return (
            $data.artifactCommit -ceq $env:GITHUB_SHA -and $data.manifestSha256 -ceq $ManifestSha256 -and
            $data.unauthenticatedClientRejected -eq $true -and $data.removed -eq $true -and
            $data.daemonCleaned -eq $true -and $data.desktopClosed -eq $true -and
            $data.standardUserVerified -eq $true -and
            $data.passed -eq $true -and
            @($checks | Where-Object { -not $data.stages.Contains($_) }).Count -eq 0
        )
    } catch {
        return $false
    }
}

$identity = [Security.Principal.WindowsIdentity]::GetCurrent()
$principal = [Security.Principal.WindowsPrincipal]::new($identity)
if (-not $principal.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)) {
    Write-Host 'Windows launcher token is unelevated.'
    & $python @arguments
    if ($LASTEXITCODE -ne 0 -or -not (Test-OrdinaryReceipt)) {
        throw 'The standard-user Windows fixture did not verify every required checkpoint.'
    }
    exit 0
}
Write-Host 'Windows launcher token is elevated.'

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
if ($launched) {
    $deadline = [DateTime]::UtcNow.AddMinutes(6)
    while (-not (Test-Path -LiteralPath $exitFile)) {
        if ([DateTime]::UtcNow -ge $deadline) { throw 'The Basic User desktop fixture did not return.' }
        Start-Sleep -Milliseconds 300
    }
    $code = (Get-Content -LiteralPath $exitFile -Raw).Trim()
    if ($code -ceq '0' -and (Test-OrdinaryReceipt)) {
        Write-Host 'Restricted Windows desktop fixture and required witnesses verified.'
        exit 0
    }
}
if (Test-Path -LiteralPath $trace) {
    Get-Content -LiteralPath $trace |
        Where-Object { $_ -match '^Native desktop package fixture failed: [A-Za-z_]{1,80}$' } |
        Select-Object -First 1 | Write-Host
}
# A partial standard-user receipt belongs to its own attempt; keep it.
# In the absence of any receipt, an elevated diagnostic may recover
# lifecycle witnesses, but never changes the standard-user result.
if (-not (Test-Path -LiteralPath $report)) {
    Write-Host 'Standard-user fixture unverified; trying elevated diagnostics.'
    & $python @arguments --elevated-diagnostics
}
throw 'The standard-user Windows fixture did not verify every required checkpoint.'
