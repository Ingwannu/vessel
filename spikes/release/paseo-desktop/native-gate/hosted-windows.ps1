param([Parameter(Mandatory)][string]$Inputs)
$ErrorActionPreference = 'Stop'
$Inputs = (Resolve-Path $Inputs).Path
$python = (Get-Command python -CommandType Application).Source
$smoke = Join-Path $PSScriptRoot 'smoke.py'
$manifest = (Get-FileHash (Join-Path $Inputs 'packages/SHA256SUMS') -Algorithm SHA256).Hash.ToLowerInvariant()
$report = Join-Path $Inputs 'receipt.json'
$arguments = @('-B', $smoke, '--inputs', $Inputs, '--report', $report,
    '--commit', $env:GITHUB_SHA, '--manifest-sha256', $manifest, '--suite', 'ordinary')
$identity = [Security.Principal.WindowsIdentity]::GetCurrent()
$principal = [Security.Principal.WindowsPrincipal]::new($identity)
if (-not $principal.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)) {
    & $python @arguments
    exit $LASTEXITCODE
}

# Use Windows' Basic User restriction in the current desktop login. This
# uses no second identity or password. The Python gate rejects an admin
# token, Wine, session zero and a desktop without a foreground window.
function Quote-PowerShell([string]$Value) { "'" + $Value.Replace("'", "''") + "'" }
$exitFile = Join-Path $Inputs 'restricted-exit.txt'
$trace = Join-Path $Inputs 'restricted-output.txt'
$run = '& ' + (Quote-PowerShell $python) + ' ' +
       (($arguments | ForEach-Object { Quote-PowerShell $_ }) -join ' ')
$script = $run + ' *> ' + (Quote-PowerShell $trace) +
          '; [IO.File]::WriteAllText(' + (Quote-PowerShell $exitFile) + ', [string]$LASTEXITCODE)'
$encoded = [Convert]::ToBase64String([Text.Encoding]::Unicode.GetBytes($script))
$nativeShell = Join-Path $env:SystemRoot 'System32/WindowsPowerShell/v1.0/powershell.exe'
$command = '"' + $nativeShell + '" -NoLogo -NoProfile -NonInteractive -EncodedCommand ' + $encoded
& "$env:SystemRoot/System32/runas.exe" /trustlevel:0x20000 $command *> $null
if ($LASTEXITCODE -ne 0) { throw 'The hosted runner could not create a Basic User desktop process.' }
$deadline = [DateTime]::UtcNow.AddMinutes(6)
while (-not (Test-Path -LiteralPath $exitFile)) {
    if ([DateTime]::UtcNow -ge $deadline) { throw 'The Basic User desktop fixture did not return.' }
    Start-Sleep -Milliseconds 300
}
$code = [int](Get-Content -LiteralPath $exitFile -Raw)
if ($code -ne 0 -and (Test-Path -LiteralPath $trace)) {
    Get-Content -LiteralPath $trace |
        Where-Object { $_ -match '^Native desktop package fixture failed: [A-Za-z_]{1,80}$' } |
        Select-Object -First 1 | Write-Host
}
exit $code
