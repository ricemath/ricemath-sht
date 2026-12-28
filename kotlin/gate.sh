#!/usr/bin/env bash
# Gate of the Kotlin package: generator check, build, tests and the example of the page.
set -euo pipefail
cd "$(dirname "$(readlink -f "$0")")/.."

command -v kotlinc >/dev/null 2>&1 || { echo "SKIPPED: Kotlin: kotlinc is not installed, nothing was tested"; exit 0; }
command -v javac >/dev/null 2>&1 || { echo "ERROR: Kotlin: javac is not installed"; exit 1; }
command -v java >/dev/null 2>&1 || { echo "ERROR: Kotlin: java is not installed"; exit 1; }
STDLIB="$(dirname "$(readlink -f "$(command -v kotlinc)")")/../lib/kotlin-stdlib.jar"
[ -f "$STDLIB" ] || { echo "ERROR: Kotlin: kotlin-stdlib.jar is not in $STDLIB"; exit 1; }

python3 -I tools/gen_kotlin.py --check

cargo build --release --offline --locked -p ricemath-sht-capi
LIB="$PWD/target/release/libricemath_sht_capi.so"
[ -f "$LIB" ] || { echo "ERROR: Kotlin: $LIB was not built"; exit 1; }

# The replay data is tests/fixtures/values.tsv, in the repository, as for the Java step of tools/gate.sh.
[ -f tests/fixtures/values.tsv ] || { echo "ERROR: Kotlin: tests/fixtures/values.tsv is missing"; exit 1; }

OUT=target/kotlin
rm -rf "$OUT"
mkdir -p "$OUT/java" "$OUT/main" "$OUT/test" "$OUT/example"
# shellcheck disable=SC2046
javac --release 22 -d "$OUT/java" $(find java/src/main/java -name '*.java' | sort)
# shellcheck disable=SC2046
kotlinc -Werror -jvm-target 22 -cp "$OUT/java" -d "$OUT/main" $(find kotlin/src/main/kotlin -name '*.kt' | sort)
kotlinc -Werror -jvm-target 22 -cp "$OUT/java:$OUT/main" -d "$OUT/test" kotlin/src/test/kotlin/TestMain.kt

CP="$OUT/java:$OUT/main:$STDLIB"
for t in coverage replay errors page; do
  java --enable-native-access=ALL-UNNAMED -Dricemath.sht.lib="$LIB" -cp "$CP:$OUT/test" TestMainKt "$t"
done

# The example of the page: the code and its output come from kotlin/README.md.
python3 -I - kotlin/README.md "$OUT/example" <<'PY'
import pathlib
import re
import sys

text = pathlib.Path(sys.argv[1]).read_text(encoding="utf-8")
section = text.partition("\n## Example\n")[2].partition("\n## ")[0]
code = re.search(r"```kotlin\n(.*?)```", section, re.S)
want = re.search(r"```text\n(.*?)```", section, re.S)
if not code or not want:
    sys.exit("ERROR: Kotlin: the page has no example or no output in the section Example")
out = pathlib.Path(sys.argv[2])
(out / "Example.kt").write_text(code.group(1), encoding="utf-8")
(out / "expected.txt").write_text(want.group(1), encoding="utf-8")
PY
kotlinc -Werror -jvm-target 22 -cp "$OUT/java:$OUT/main" -d "$OUT/example" "$OUT/example/Example.kt"
java --enable-native-access=ALL-UNNAMED -Dricemath.sht.lib="$LIB" -cp "$CP:$OUT/example" ExampleKt > "$OUT/example/actual.txt"
diff "$OUT/example/expected.txt" "$OUT/example/actual.txt" || { echo "ERROR: Kotlin: the example output differs from the page"; exit 1; }
echo "Kotlin: tests and example passed"
