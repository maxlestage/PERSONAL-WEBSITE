#!/usr/bin/env bash
# Construit les îlots WebAssembly dans target/wasm-pkg, où portfolio-build les lit.
set -euo pipefail
cd "$(dirname "$0")/.."

# La même version que la dépendance wasm-bindgen de portfolio-ui.
version=$(sed -n 's/^wasm-bindgen = "=\(.*\)"$/\1/p' crates/portfolio-ui/Cargo.toml)
test -n "$version"

if [ "$(wasm-bindgen --version 2>/dev/null || true)" != "wasm-bindgen $version" ]; then
  if [ "$(uname -sm)" = "Linux x86_64" ]; then
    mkdir -p target/tools
    curl -sSfL "https://github.com/wasm-bindgen/wasm-bindgen/releases/download/${version}/wasm-bindgen-${version}-x86_64-unknown-linux-musl.tar.gz" \
      | tar -xz --strip-components=1 -C target/tools
    export PATH="$PWD/target/tools:$PATH"
  else
    cargo install wasm-bindgen-cli --version "$version" --locked
  fi
fi

cargo build -p portfolio-ui --lib --target wasm32-unknown-unknown --profile wasm-release
rm -rf target/wasm-pkg
wasm-bindgen --target web --no-typescript --remove-name-section --remove-producers-section \
  --out-dir target/wasm-pkg target/wasm32-unknown-unknown/wasm-release/portfolio_ui.wasm
