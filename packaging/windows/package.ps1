param(
    [Parameter(Mandatory = $true)]
    [string]$Version,
    [string]$BinaryPath = "target/release/chercio.exe",
    [string]$OutDir = "dist"
)

$ErrorActionPreference = "Stop"

$CleanVersion = $Version.TrimStart("v")
$RootDir = (Resolve-Path (Join-Path $PSScriptRoot "..\..")).Path
$IconPath = Join-Path $RootDir "assets\brand\desktop\chercio.ico"
$IssPath = Join-Path $PSScriptRoot "chercio.iss"

if (-not (Test-Path -LiteralPath $BinaryPath)) {
    throw "Windows binary not found: $BinaryPath"
}
if (-not (Test-Path -LiteralPath $IconPath)) {
    throw "Windows icon not found: $IconPath"
}

$AbsOutDir = [System.IO.Path]::GetFullPath($OutDir)
New-Item -ItemType Directory -Force -Path $AbsOutDir | Out-Null

$BundleName = "Chercio-$CleanVersion-windows-x64"
$BundleDir = Join-Path $AbsOutDir $BundleName
if (Test-Path -LiteralPath $BundleDir) {
    Remove-Item -Recurse -Force -LiteralPath $BundleDir
}
New-Item -ItemType Directory -Force -Path $BundleDir | Out-Null

$AppExe = Join-Path $BundleDir "Chercio.exe"
Copy-Item -LiteralPath $BinaryPath -Destination $AppExe -Force
Copy-Item -LiteralPath $IconPath -Destination (Join-Path $BundleDir "chercio.ico") -Force

$Readme = @"
Chercio $CleanVersion (Windows x64)
Created by Alireza Nikzad - https://nikzad.dev
Source & releases: https://github.com/deaduchiha/chercio

Quick start:
  1. Run Chercio.exe (no account or login required for offline Draft Lab).
  2. Optional: open Settings to configure your Cloudflare Worker proxy URL for Player Lookup.
  3. League Client Live Sync is always on and automatically connects read-only when League opens
     (no auto-lock, no auto-pick, no auto-ban, no overlays, no hidden lobby lookups).

If Windows SmartScreen shows "Windows protected your PC" on an unsigned build:
  Click "More info" -> "Run anyway" (verify the SHA-256 hash against SHA256SUMS.txt first).

Disclaimer:
  Chercio isn't endorsed by Riot Games and doesn't reflect the views or opinions of Riot Games
  or anyone officially involved in producing or managing Riot Games properties.
  Riot Games, and all associated properties are trademarks or registered trademarks of Riot Games, Inc.
"@
Set-Content -LiteralPath (Join-Path $BundleDir "README.txt") -Value $Readme -Encoding UTF8

$ZipPath = Join-Path $AbsOutDir "$BundleName.zip"
if (Test-Path -LiteralPath $ZipPath) {
    Remove-Item -Force -LiteralPath $ZipPath
}
Compress-Archive -Path $BundleDir -DestinationPath $ZipPath -CompressionLevel Optimal

$Artifacts = @($ZipPath)

# Optionally compile Inno Setup 6 installer if ISCC.exe is installed
$Iscc = (Get-Command "ISCC.exe" -ErrorAction SilentlyContinue)?.Source
if (-not $Iscc) {
    $DefaultIscc = "C:\Program Files (x86)\Inno Setup 6\ISCC.exe"
    if (Test-Path -LiteralPath $DefaultIscc) {
        $Iscc = $DefaultIscc
    }
}

if ($Iscc) {
    Write-Host "Building Inno Setup installer with $Iscc"
    & $Iscc `
        "/DAppVersion=$CleanVersion" `
        "/DAppBinary=$AppExe" `
        "/DAppIcon=$IconPath" `
        "/DOutDir=$AbsOutDir" `
        $IssPath
    if ($LASTEXITCODE -ne 0) {
        throw "ISCC.exe failed with exit code $LASTEXITCODE"
    }
    $SetupExe = Join-Path $AbsOutDir "$BundleName-setup.exe"
    if (Test-Path -LiteralPath $SetupExe) {
        $Artifacts += $SetupExe
    }
} else {
    Write-Warning "Inno Setup (ISCC.exe) not found; skipping installer .exe build."
}

foreach ($File in $Artifacts) {
    $Hash = (Get-FileHash -Algorithm SHA256 -LiteralPath $File).Hash.ToLowerInvariant()
    $Name = [System.IO.Path]::GetFileName($File)
    Set-Content -LiteralPath "$File.sha256" -Value "$Hash  $Name" -Encoding ASCII
    Write-Host "Packaged: $File ($Hash)"
}
