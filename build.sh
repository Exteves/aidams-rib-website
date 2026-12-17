#!/usr/bin/env bash
set -euo pipefail
export PATH="$HOME/.cargo/bin:$PATH"
if ! command -v rustup >/dev/null; then
  installer_dir=$(mktemp -d)
  installer="$installer_dir/rustup-init"
  trap 'rm -f "$installer" && rmdir "$installer_dir"' EXIT
  curl -fsSL --retry 3 https://static.rust-lang.org/rustup/archive/1.29.3/x86_64-unknown-linux-gnu/rustup-init -o "$installer"
  echo "b1c8cb14e30889e7e2999e6b69e62d9e9b9ffc0f4df8180564d306d9680e6c55  $installer" | sha256sum -c -
  chmod +x "$installer"
  "$installer" -y --profile minimal --no-modify-path --default-toolchain 1.100.1
fi
if [[ "$(rustc --version 2>/dev/null || true)" != "rustc 1.100.1 "* ]]; then
  rustup toolchain install 1.100.1 --profile minimal
  export RUSTUP_TOOLCHAIN=1.100.1
fi
rustup target add wasm32-unknown-unknown

# The CLI must match the wasm-bindgen version in Cargo.lock.
version=0.2.130
tools="$PWD/target/tools"
mkdir -p "$tools"
export PATH="$tools:$PATH"
if [[ "$(wasm-bindgen --version 2>/dev/null || true)" != "wasm-bindgen $version" ]]; then
  archive="wasm-bindgen-$version-x86_64-unknown-linux-musl"
  curl -fsSL --retry 3 "https://github.com/wasm-bindgen/wasm-bindgen/releases/download/$version/$archive.tar.gz" -o "$tools/bindgen.tar.gz"
  echo "9687f3bb551b9f66f37ed32a40d7913a00f7962db653054e56857bc306c3227f  $tools/bindgen.tar.gz" | sha256sum -c -
  tar -xzf "$tools/bindgen.tar.gz" -C "$tools" --strip-components=1 "$archive/wasm-bindgen"
fi

cargo test --locked
cargo build --release --locked --target wasm32-unknown-unknown
wasm=target/wasm32-unknown-unknown/release/aidamsrib.wasm
name="aidamsrib-$(sha256sum "$wasm" | cut -c1-12)"
mkdir -p public/pkg
rm -f public/pkg/aidamsrib-*.js public/pkg/aidamsrib-*.wasm
wasm-bindgen --target web --no-typescript --remove-name-section --remove-producers-section --out-dir public/pkg --out-name "$name" "$wasm"
printf 'import init from "./%s.js";\nawait init();\n' "$name" > "public/pkg/$name-init.js"
cargo run --locked --quiet -- "pkg/$name-init.js" > public/index.html

# Give each revision a fresh URL even while browsers cache the previous CSS.
style="site-$(sha256sum public/site.css | cut -c1-12).css"
cp public/site.css "public/$style"
sed -i "s|href=\"site.css\"|href=\"$style\"|" public/index.html
