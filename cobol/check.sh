#!/usr/bin/env bash
# Build the COBOL tests against the C library and run them.
# The C library must be built first: cargo build --release --manifest-path capi/Cargo.toml
set -euo pipefail
cd "$(dirname "$0")/.."
root="$PWD"
# The system compiler has the GMP header that cobc needs; other tool folders may not.
export PATH="/usr/bin:/bin:$PATH"
export COB_CC=/usr/bin/gcc
command -v cobc >/dev/null || { echo "FAILED: required tool cobc is missing"; exit 1; }
cobc -V | head -1 | grep -E 'GnuCOBOL\) ([3-9]|[1-9][0-9])\.' >/dev/null \
  || { echo "FAILED: cobc must be GnuCOBOL 3 or later"; exit 1; }
python3 -I cobol/tools/gen_shim.py --check
out="$(mktemp -d)"
trap 'rm -rf "$out"' EXIT
gcc -std=c11 -Wall -Wextra -Werror -O2 -I capi/include -c cobol/src/ricemath_sht_cobol.c -o "$out/shim.o"
cd cobol/tests
cobc -x -fixed -I ../copy -o "$out/test_fixtures" test_fixtures.cob "$out/shim.o" \
  -L"$root/target/release" -l:libricemath_sht_capi.a -lm -ldl -lpthread
"$out/test_fixtures"
cobc -x -fixed -I ../copy -o "$out/test_roundtrip" test_roundtrip.cob "$out/shim.o" \
  -L"$root/target/release" -l:libricemath_sht_capi.a -lm -ldl -lpthread
"$out/test_roundtrip"
python3 -I "$root/cobol/tests/check_readme.py" "$out/shim.o" "$root/target/release"
