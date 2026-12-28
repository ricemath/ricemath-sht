#!/usr/bin/env bash
# Gate of the Swift package: generator check, build, tests and the example of the page.
set -euo pipefail
cd "$(dirname "$(readlink -f "$0")")/.."

command -v swift >/dev/null 2>&1 || { echo "SKIPPED: Swift: swift is not installed, nothing was tested"; exit 0; }

python3 -I tools/gen_swift.py --check

cargo build --release --offline --locked -p ricemath-sht-capi
LIB="$PWD/target/release/libricemath_sht_capi.so"
[ -f "$LIB" ] || { echo "ERROR: Swift: $LIB was not built"; exit 1; }

# The replay data is tests/fixtures/values.tsv, in the repository, as for the Java step of tools/gate.sh.
# No command writes it, so the gate only checks that it is there.
[ -f tests/fixtures/values.tsv ] || { echo "ERROR: Swift: tests/fixtures/values.tsv is missing"; exit 1; }

OUT="$PWD/target/swift"
mkdir -p "$OUT"
FLAGS=(--package-path swift --scratch-path "$OUT" -Xswiftc -warnings-as-errors
  -Xlinker -L -Xlinker "$PWD/target/release" -Xlinker -rpath -Xlinker "$PWD/target/release")

swift build "${FLAGS[@]}" --build-tests
swift test "${FLAGS[@]}" 2>&1 | tee "$OUT/test.log"
if grep -qi "skipped" "$OUT/test.log"; then echo "ERROR: Swift: a test was skipped"; exit 1; fi
COUNT=$(sed -n 's/.*Executed \([0-9][0-9]*\) tests\{0,1\}.*/\1/p' "$OUT/test.log" | tail -n 1)
if [ -z "$COUNT" ] || [ "$COUNT" -lt 1 ]; then echo "ERROR: Swift: no XCTest test was executed"; exit 1; fi
if ! grep -q "with 0 failures" "$OUT/test.log"; then echo "ERROR: Swift: a test failed"; exit 1; fi

# The example of the page: the code and its output come from swift/README.md.
python3 -I - swift/README.md swift/Sources/RiceMathShtExample/main.swift "$OUT/expected.txt" <<'PY'
import pathlib
import re
import sys

text = pathlib.Path(sys.argv[1]).read_text(encoding="utf-8")
section = text.partition("\n## Example\n")[2].partition("\n## ")[0]
code = re.search(r"```swift\n(.*?)```", section, re.S)
want = re.search(r"```text\n(.*?)```", section, re.S)
if not code or not want:
    sys.exit("ERROR: Swift: the page has no example or no output in the section Example")
if pathlib.Path(sys.argv[2]).read_text(encoding="utf-8") != code.group(1):
    sys.exit("ERROR: Swift: the example of the page is not the program RiceMathShtExample")
pathlib.Path(sys.argv[3]).write_text(want.group(1), encoding="utf-8")
PY
swift run "${FLAGS[@]}" RiceMathShtExample > "$OUT/actual.txt"
diff "$OUT/expected.txt" "$OUT/actual.txt" || { echo "ERROR: Swift: the example output differs from the page"; exit 1; }
echo "Swift: $COUNT tests and the example passed"
