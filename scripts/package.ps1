param(
    [string]$Version = "",
    [string]$QtDir = "",
    [string]$OutputDir = "dist",
    [switch]$SkipBuild
)

$ErrorActionPreference = "Continue"
$Root = Split-Path -Parent $PSScriptRoot
Set-Location $Root

if (-not $Version) {
    $cargo = Get-Content (Join-Path $Root "Cargo.toml") -Raw
    if ($cargo -match '(?ms)\[workspace\.package\].*?^version\s*=\s*"([^"]+)"') {
        $Version = $Matches[1]
    } else {
        throw "Unable to read workspace version from Cargo.toml"
    }
}
if ($Version.StartsWith("v") -or $Version.StartsWith("V")) {
    $Version = $Version.Substring(1)
}

if (-not $QtDir) {
    if ($env:FT_QT_DIR) {
        $QtDir = $env:FT_QT_DIR
    } elseif ($env:QT_ROOT_DIR) {
        $QtDir = $env:QT_ROOT_DIR
    } else {
        $QtDir = "D:\Qt\6.8.3\msvc2022_64"
    }
}
$QtBin = Join-Path $QtDir "bin"
$WinDeployQt = Join-Path $QtBin "windeployqt.exe"
if (-not (Test-Path $WinDeployQt)) {
    throw "windeployqt.exe not found under $QtBin"
}

$env:PATH = "$env:USERPROFILE\.cargo\bin;$QtBin;$env:PATH"
$env:QMAKE = Join-Path $QtBin "qmake.exe"
$env:QT_VERSION_MAJOR = "6"

if (-not $SkipBuild) {
    & cargo build --release -p ft-app-qt
    if ($LASTEXITCODE -ne 0) {
        throw "cargo build --release failed"
    }
}

$exe = Join-Path $Root "target\release\Obsidian.exe"
if (-not (Test-Path $exe)) {
    throw "Missing built executable: $exe"
}

$dist = Join-Path $Root $OutputDir
New-Item -ItemType Directory -Force -Path $dist | Out-Null
$stageName = "Obsidian-$Version-windows-x64"
$stage = Join-Path $dist $stageName
if (Test-Path $stage) {
    Remove-Item -Recurse -Force $stage
}
New-Item -ItemType Directory -Force -Path $stage | Out-Null
Copy-Item -LiteralPath $exe -Destination (Join-Path $stage "Obsidian.exe")

& $WinDeployQt --release --qmldir (Join-Path $Root "crates\ft-app-qt\ui") --dir $stage (Join-Path $stage "Obsidian.exe")
if ($LASTEXITCODE -ne 0) {
    throw "windeployqt failed with exit code $LASTEXITCODE"
}

foreach ($file in @("README.md", "CHANGELOG.md")) {
    $source = Join-Path $Root $file
    if (Test-Path $source) {
        Copy-Item -LiteralPath $source -Destination (Join-Path $stage $file)
    }
}

$zip = Join-Path $dist "$stageName.zip"
if (Test-Path $zip) {
    Remove-Item -Force $zip
}
Compress-Archive -Path (Join-Path $stage "*") -DestinationPath $zip -CompressionLevel Optimal
$hash = (Get-FileHash -Algorithm SHA256 -Path $zip).Hash.ToLower()
$hashLine = "$hash  $stageName.zip"
Set-Content -LiteralPath "$zip.sha256" -Value $hashLine -Encoding ASCII

Write-Output "PACKAGED $zip"
Write-Output "SHA256 $hash"
