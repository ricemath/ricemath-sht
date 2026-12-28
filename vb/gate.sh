#!/usr/bin/env bash
# Gate of the Visual Basic package: build, tests and the example of the page.
set -euo pipefail
cd "$(dirname "$(readlink -f "$0")")/.."

command -v dotnet >/dev/null 2>&1 || { echo "SKIPPED: Visual Basic: dotnet is not installed, nothing was tested"; exit 0; }

cargo build --release --offline --locked -p ricemath-sht-capi
LIB="$PWD/target/release/libricemath_sht_capi.so"
[ -f "$LIB" ] || { echo "ERROR: Visual Basic: $LIB was not built"; exit 1; }

# The replay data is tests/fixtures/values.tsv, in the repository, as for the C# step of tools/gate.sh.
[ -f tests/fixtures/values.tsv ] || { echo "ERROR: Visual Basic: tests/fixtures/values.tsv is missing"; exit 1; }

export DOTNET_CLI_TELEMETRY_OPTOUT=1 DOTNET_NOLOGO=1
OUT=target/vb
mkdir -p "$OUT/nosrc" "$OUT/example"

# The example of the page: the code and its output come from vb/README.md.
python3 -I - vb/README.md vb/example/Program.vb "$OUT/example" <<'PY'
import pathlib
import re
import sys

text = pathlib.Path(sys.argv[1]).read_text(encoding="utf-8")
section = text.partition("\n## Example\n")[2].partition("\n## ")[0]
code = re.search(r"```vb\n(.*?)```", section, re.S)
want = re.search(r"```text\n(.*?)```", section, re.S)
if not code or not want:
    sys.exit("ERROR: Visual Basic: the page has no example or no output in the section Example")
pathlib.Path(sys.argv[2]).write_text(code.group(1), encoding="utf-8")
(pathlib.Path(sys.argv[3]) / "expected.txt").write_text(want.group(1), encoding="utf-8")
PY

for project in vb/example/Example.vbproj vb/tests/RiceMath.Sht.Vb.Tests.vbproj; do
  dotnet restore "$project" -nologo -v q -p:RestoreSources="$PWD/$OUT/nosrc"
  dotnet build "$project" -c Release --no-restore -warnaserror -nologo -v q
done

export RICEMATH_SHT_LIB="$LIB"
dotnet "$OUT/bin/RiceMath.Sht.Vb.Tests/Release/net10.0/RiceMath.Sht.Vb.Tests.dll"
dotnet "$OUT/bin/Example/Release/net10.0/Example.dll" > "$OUT/example/actual.txt"
diff "$OUT/example/expected.txt" "$OUT/example/actual.txt" || { echo "ERROR: Visual Basic: the example output differs from the page"; exit 1; }
echo "Visual Basic: tests and example passed"
