#!/usr/bin/env bash
# Required verification entry for Fairliny-Registrar.
set -euo pipefail
cd "$(dirname "$0")/.."

cargo fmt --all -- --check
# Check emitted artifacts, including cached builds, independently of old files in target/.
cargo build --locked --workspace --bins --message-format=json | python3 -c '
import json, sys
bins = {m["target"]["name"] for m in map(json.loads,sys.stdin)
        if m.get("reason") == "compiler-artifact" and m.get("executable") and "bin" in m["target"]["kind"]}
if bins != {"flr"}:
    sys.exit(f"unexpected default binaries: {sorted(bins)}")
print("default binaries: flr")
'
cargo clippy --locked --workspace --all-targets --all-features -- -D warnings
cargo clippy --locked --workspace --lib --bin flr -- -D warnings -D clippy::panic -D clippy::panic_in_result_fn -D clippy::let_underscore_must_use
cargo test --workspace --locked --all-features
