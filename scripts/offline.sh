#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
mkdir -p target/local
rustc --edition=2024 -O --crate-name oclunex --crate-type lib --cfg 'feature="security"' --cfg 'feature="git"' src/lib.rs -o target/local/liboclunex.rlib
rustc --edition=2024 -O --cfg 'feature="security"' --cfg 'feature="git"' src/cli/main.rs --extern oclunex=target/local/liboclunex.rlib -o target/local/oclunex
target/local/oclunex --json metadata Cargo.toml
