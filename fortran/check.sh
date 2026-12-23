#!/usr/bin/env bash
# Build the Fortran package against the C library and run its tests.
# The C library must be built first: cargo build --release --manifest-path capi/Cargo.toml
set -euo pipefail
cd "$(dirname "$0")/.."
root="$PWD"
python3 -I fortran/tools/gen_binding.py --check
cd fortran
fpm test --flag "-std=f2018 -Wall -Wextra -Werror=conversion -fcheck=all" \
  --link-flag "$root/target/release/libricemath_sht_capi.a"
