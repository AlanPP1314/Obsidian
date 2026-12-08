# Build helper for the Windows GNU toolchain.
# See scripts/build.sh for the rationale.
param([Parameter(ValueFromRemainingArguments = $true)][string[]]$CargoArgs)

$Root = Split-Path -Parent $PSScriptRoot
$ShimDir = Join-Path $Root 'target\tools'
$Shim = Join-Path $ShimDir 'dlltool.exe'

if (-not (Test-Path $Shim)) {
    New-Item -ItemType Directory -Force -Path $ShimDir | Out-Null
    rustc -O (Join-Path $Root 'tools\dlltool-shim\src\main.rs') -o $Shim
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
}

$Env:PATH = "$ShimDir;$Env:PATH"
& cargo @CargoArgs
exit $LASTEXITCODE
