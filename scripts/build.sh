#!/usr/bin/env bash
# Build helper for the Windows toolchains.
#
# GNU target: rustc calls `dlltool` when a crate uses #[link(kind = "raw-dylib")],
# but the rustup GNU toolchain does not ship a working assembler for it. This
# script builds the small MSVC-backed shim once and puts it on PATH.
#
# MSVC target: no shim is needed; the linker handles .lib files natively.
#
# Qt: when a local Qt 6 SDK is present, export QMAKE (and QT_VERSION_MAJOR) so
# cxx-qt-build can locate the installation without polluting system env vars.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"

if ! command -v cargo >/dev/null 2>&1; then
  export PATH="$HOME/.cargo/bin:$PATH"
fi

HOST="$(rustc -vV | sed -n 's/^host: //p')"
if [[ "$HOST" == *-windows-gnu ]]; then
  SHIM_DIR="$ROOT/target/tools"
  SHIM="$SHIM_DIR/dlltool.exe"
  if [[ ! -f "$SHIM" ]]; then
    mkdir -p "$SHIM_DIR"
    rustc -O "$ROOT/tools/dlltool-shim/src/main.rs" -o "$SHIM"
  fi
  export PATH="$SHIM_DIR:$PATH"
fi

QT_DIR="${FT_QT_DIR:-D:/Qt/6.8.3/msvc2022_64}"
if [[ -z "${QMAKE:-}" && -f "$QT_DIR/bin/qmake.exe" ]]; then
  export QMAKE="$QT_DIR/bin/qmake.exe"
  export QT_VERSION_MAJOR=6
  # MSYS only converts POSIX-style entries when spawning native processes, so
  # the PATH entry must use /d/... form while QMAKE stays a Windows path.
  QT_DIR_POSIX="$(cd "$QT_DIR" && pwd)"
  export PATH="$QT_DIR_POSIX/bin:$PATH"
fi

exec cargo "$@"
