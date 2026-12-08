#!/usr/bin/env bash
# Build helper for the Windows GNU toolchain.
#
# rustc calls `dlltool` when a crate uses #[link(kind = "raw-dylib")], but the
# rustup GNU toolchain does not ship a working assembler for it. This script
# builds the small MSVC-backed shim once and puts it on PATH, then forwards all
# arguments to cargo.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
SHIM_DIR="$ROOT/target/tools"
SHIM="$SHIM_DIR/dlltool.exe"

if [[ ! -f "$SHIM" ]]; then
  mkdir -p "$SHIM_DIR"
  rustc -O "$ROOT/tools/dlltool-shim/src/main.rs" -o "$SHIM"
fi

if ! command -v cargo >/dev/null 2>&1; then
  export PATH="$HOME/.cargo/bin:$PATH"
fi

export PATH="$SHIM_DIR:$PATH"
exec cargo "$@"
