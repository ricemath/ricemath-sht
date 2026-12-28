#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$(readlink -f "$0")")/.."

command -v php >/dev/null 2>&1 || { echo "SKIPPED: PHP: php is not installed, nothing was tested"; exit 0; }

php -r 'if (PHP_VERSION_ID < 80200) { fwrite(STDERR, "ERROR: PHP: PHP is older than 8.2\n"); exit(1); } if (!extension_loaded("ffi")) { fwrite(STDERR, "ERROR: PHP: extension_loaded(\"ffi\") is false\n"); exit(1); }'

python3 -I tools/gen_php.py --check

cargo build --release --offline --locked -p ricemath-sht-capi
LIB="$PWD/target/release/libricemath_sht_capi.so"
[ -f "$LIB" ] || { echo "ERROR: PHP: $LIB was not built"; exit 1; }

# The Java step of tools/gate.sh reads tests/fixtures/values.tsv from the repository.
# It does not write that file. Copy it here so this step does not depend on an earlier step.
mkdir -p target/php
cp tests/fixtures/values.tsv target/php/values.tsv

while IFS= read -r file; do
  php -l "$file" >/dev/null
done < <(find php -name '*.php' | sort)

export RICEMATH_SHT_LIB="$LIB"
export LC_ALL=C
for test in coverage replay errors loader page; do
  php -d ffi.enable=1 "php/tests/${test}.php"
done

python3 -I - php/README.md target/php <<'PY'
import pathlib
import re
import sys

text = pathlib.Path(sys.argv[1]).read_text(encoding="utf-8")
section = text.partition("\n## Example\n")[2].partition("\n## ")[0]
code = re.search(r"```php\n(.*?)```", section, re.S)
want = re.search(r"```text\n(.*?)```", section, re.S)
if not code or not want:
    sys.exit("ERROR: PHP: the page has no example or no output in the section Example")
out = pathlib.Path(sys.argv[2])
(out / "example.php").write_text(code.group(1), encoding="utf-8")
(out / "expected.txt").write_text(want.group(1), encoding="utf-8")
PY
php -d ffi.enable=1 target/php/example.php > target/php/actual.txt
diff -u target/php/expected.txt target/php/actual.txt || { echo "ERROR: PHP: the example output differs from the page"; exit 1; }
echo "PHP: tests and example passed"
