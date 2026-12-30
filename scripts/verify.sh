#!/usr/bin/env bash
set -euo pipefail
cargo test --locked
mkdir -p target
cargo run --locked --manifest-path tools/idl/Cargo.toml > target/generated.json
cmp idl/raywink_registry.json target/generated.json
set -eu
export PATH="$HOME/sbf/rust/bin:$HOME/sbf/llvm/bin:$PATH"
rustc -V
cargo build --locked --release --target sbpfv3-solana-solana > "$HOME/sbf-build.log" 2>&1 || { tail -18 "$HOME/sbf-build.log";exit 1; }
mkdir -p target/deploy
llvm-objcopy --strip-all target/sbpfv3-solana-solana/release/raywink_registry.so target/deploy/raywink_registry.so
sha256sum target/deploy/raywink_registry.so
echo '021e96ad17326e4f183d46cd7ee8df424d3ccd672939319f4e944f4c28dc8096  target/deploy/raywink_registry.so' | sha256sum -c -
"$HOME/rwsim/bin/python" tests/simulator.py > "$HOME/vm.log" 2>&1 || { head -23 "$HOME/vm.log";exit 1; }
tail -6 "$HOME/vm.log"
node tests/layout.cjs
node verify-observation.cjs
