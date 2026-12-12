# Build helper for the Windows toolchains.
# See scripts/build.sh for the rationale.
param([Parameter(ValueFromRemainingArguments = $true)][string[]]$CargoArgs)

$Root = Split-Path -Parent $PSScriptRoot

if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) {
    $Env:PATH = "$HOME\.cargo\bin;$Env:PATH"
}

$HostTriple = (& rustc -vV | Select-String '^host: ' | ForEach-Object { $_.ToString().Substring(6).Trim() })
if ($HostTriple -like '*-windows-gnu') {
    $ShimDir = Join-Path $Root 'target\tools'
    $Shim = Join-Path $ShimDir 'dlltool.exe'
    if (-not (Test-Path $Shim)) {
        New-Item -ItemType Directory -Force -Path $ShimDir | Out-Null
        rustc -O (Join-Path $Root 'tools\dlltool-shim\src\main.rs') -o $Shim
        if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
    }
    $Env:PATH = "$ShimDir;$Env:PATH"
}

if ($env:FT_QT_DIR) { $QtDir = $env:FT_QT_DIR } else { $QtDir = 'D:\Qt\6.8.3\msvc2022_64' }
$QMake = Join-Path $QtDir 'bin\qmake.exe'
if (-not $env:QMAKE -and (Test-Path $QMake)) {
    $env:QMAKE = $QMake
    $env:QT_VERSION_MAJOR = '6'
    $Env:PATH = (Join-Path $QtDir 'bin') + ';' + $Env:PATH
}

& cargo @CargoArgs
exit $LASTEXITCODE
