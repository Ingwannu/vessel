param([Parameter(Mandatory)][string]$Destination)
$ErrorActionPreference = 'Stop'

$archive = Join-Path $Destination 'nsis-3.11.zip'
$package = Join-Path $Destination 'nsis.portable.3.11.0.nupkg'
$directory = Join-Path $Destination 'nsis-3.11'
$expected = 'c7d27f780ddb6cffb4730138cd1591e841f4b7edb155856901cdf5f214394fa1'

function Test-ExpectedDigest([string]$File, [string]$Digest) {
    return (Test-Path -LiteralPath $File -PathType Leaf) -and
        (Get-FileHash -LiteralPath $File -Algorithm SHA256).Hash.ToLowerInvariant() -eq $Digest
}

function Receive-VerifiedFile([string]$Url, [string]$File, [string]$Digest) {
    try {
        Invoke-WebRequest -Uri $Url -OutFile $File -TimeoutSec 35
        if (Test-ExpectedDigest $File $Digest) { return $true }
    } catch {
        # The next mirror gets its own request and the same trust check.
    }
    Remove-Item -LiteralPath $File -ErrorAction SilentlyContinue
    return $false
}

# The generic SourceForge address can serve different content to CI. The
# release digest is the trust boundary for every route, including the fallback.
$vendorPath = 'project/nsis/NSIS%203/3.11/nsis-3.11.zip'
$verified = Receive-VerifiedFile "https://master.dl.sourceforge.net/${vendorPath}?viasf=1" $archive $expected
if (-not $verified) {
    $verified = Receive-VerifiedFile "https://netix.dl.sourceforge.net/$vendorPath" $archive $expected
}
if (-not $verified) {
    $portable = 'https://community.chocolatey.org/api/v2/package/nsis.portable/3.11.0'
    $portableDigest = 'af321371b90cea3f42fd35038ce3a59c665c722a123d561a27219d788fe0b33a'
    if (-not (Receive-VerifiedFile $portable $package $portableDigest)) {
        throw 'The pinned NSIS archive was unavailable from the verified sources.'
    }
    # Extract only the upstream ZIP from the package. No packaging scripts run.
    Add-Type -AssemblyName System.IO.Compression.FileSystem
    $wrapper = [IO.Compression.ZipFile]::OpenRead($package)
    try {
        $entry = $wrapper.GetEntry('tools/nsis-3.11.zip')
        if ($null -eq $entry) { throw 'The package lacks the vendor NSIS archive.' }
        [IO.Compression.ZipFileExtensions]::ExtractToFile($entry, $archive, $false)
    } finally {
        $wrapper.Dispose()
    }
}
if (-not (Test-ExpectedDigest $archive $expected)) {
    throw 'The NSIS vendor archive checksum did not match.'
}
Expand-Archive -LiteralPath $archive -DestinationPath $directory
$compiler = Join-Path $directory 'nsis-3.11/makensis.exe'
if (-not (Test-Path -LiteralPath $compiler -PathType Leaf)) {
    throw 'The portable NSIS compiler launcher was not found.'
}
"VESSEL_NSIS=$compiler" >> $env:GITHUB_ENV
