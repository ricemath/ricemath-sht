#!/usr/bin/env bash
# The gate: every check of the repository. Run from anywhere: nice -n 10 tools/gate.sh
# Offline on purpose: nothing here may reach the network. The last line of a green run is
# "GATE GREEN".
set -euo pipefail
export PATH="$HOME/.local/rlang/bin:$HOME/.local/bin:$HOME/.cargo/bin:$PATH"
cd "$(dirname "$0")/.."
# A review names the base commit of the change: the steps of the languages that the change does not
# touch are left out first. When a step of this shorter gate fails, the whole gate decides.
if [ "$#" -eq 0 ] && [ -n "${SKYBUILD_REVIEW_BASE:-}" ]; then
  mkdir -p target
  if python3 -I tools/gate_scope.py target/gate-scoped.sh; then
    SCOPED=$(cat target/gate-scoped.sh)
    if env -u SKYBUILD_REVIEW_BASE bash -c "$SCOPED" "$PWD/tools/gate.sh"; then exit 0; fi
    printf '\n== A step of the shorter gate failed: the whole gate runs now\n'
  fi
  unset SKYBUILD_REVIEW_BASE
fi
GATE_ROOT=$PWD
export RICEMATH_REPO_TESTS=1
JS_TOOLS="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}"; PATH="$JS_TOOLS/node_modules/.bin:$PATH"
PATH="$PATH:$HOME/perl5/bin:$HOME/.local/go/bin:$HOME/go/bin"; export PERL5LIB="$HOME/perl5/lib/perl5${PERL5LIB:+:$PERL5LIB}"
[ -d "$HOME/.local/opt/gnatcheck/gate-bin" ] && PATH="$HOME/.local/opt/gnatcheck/gate-bin:$PATH"
export PATH
# shellcheck source=tools/gate_tools.sh
. tools/gate_tools.sh
# Every program that a step needs. A run stops here, in its first seconds, and names all that are missing.
GATE_TOOLS=(python3 cargo rustc rustup gcc g++ cc pkg-config clang-tidy cppcheck node npm tsc eslint prettier
  ruff mypy javac javadoc java jar dotnet R Rscript gfortran fpm cobc perl podchecker perlcritic perltidy prove
  x86_64-w64-mingw32-gcc wine go gofumpt goimports staticcheck golangci-lint gnat gprbuild gnatformat gnatcheck
  gnatprove mh_style mh_lint mh_metric octave mkoctfile)
require_tools "${GATE_TOOLS[@]}" || exit 1
export CARGO_NET_OFFLINE=true
J="-j 2"

step() { printf '\n== %s\n' "$*"; }

python3 -I tools/parts.py --write
python3 -I tools/parts.py --check
python3 -I tools/bibliography.py --write
step "fixtures match tests/fixtures/MANIFEST (standard-library check)"
python3 -I tools/check_fixtures.py
python3 -I tools/check_pages.py
python3 -I tools/check_pages.py --self-test
python3 -I tools/check_language_functions.py
python3 -I tools/check_language_functions.py --self-test

step "spec files cover every public function (standard-library check)"
python3 -I tools/check_specs.py

step "sources and methods register (standard-library check)"
python3 -I tools/bibliography.py --check

step "third-party notices (standard-library check)"
python3 -I tools/third_party_notices.py --check
python3 -I -m unittest discover -s tests/bibliography

step "cargo fmt --check"
cargo fmt --all --check

step "cargo clippy -D warnings"
cargo clippy --offline --locked $J --workspace --all-targets -- -D warnings

have() { command -v "$1" >/dev/null 2>&1 || { echo "MISSING TOOL: $1"; exit 1; }; }
step "lint standard v1"
python3 -I tools/lint/check_lints.py
python3 -I tools/lint/check_lints.py --self-test
step "C header matches exports"
python3 -I tools/gen_capi.py --check
step "C lint v1"
C_INC="-I capi/include"; C_HEADERS="capi/include/*.h"; C_FILES=$(find capi -name '*.c' 2>/dev/null | sort || true)
if [ -z "$C_FILES" ]; then echo "No C files: no C lint"
elif have gcc; then
  W="-Wall -Wextra -Wpedantic -Werror"
  cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
  for f in $C_FILES; do gcc -std=c99 $W -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $C_INC -c "$f" -o /dev/null; done
  for h in $C_HEADERS; do echo "#include \"$h\"" | gcc -std=c11 $W -fsyntax-only -I . -x c -; echo "#include \"$h\"" | g++ -std=c++11 $W -fsyntax-only -I . -x c++ -; done
  if [ -f capi/tests/smoke.c ]; then gcc -std=c99 -g -fsanitize=address,undefined -fno-sanitize-recover=all $C_INC capi/tests/smoke.c target/release/lib*_capi.a -ldl -lpthread -lm -o target/release/lint-asan; target/release/lint-asan > /dev/null; fi
  step "C99 smoke and four threads"
  gcc -std=c99 $W $C_INC capi/tests/smoke.c target/release/libricemath_sht_capi.a -ldl -lpthread -lm -o target/release/capi-smoke
  target/release/capi-smoke
  step "documented C example"
  gcc -std=c99 $W $C_INC capi/tests/example.c target/release/libricemath_sht_capi.a -ldl -lpthread -lm -o target/release/capi-example
  test "$(target/release/capi-example)" = "index=4"
  if have clang-tidy; then clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet $C_FILES -- -std=c99 $C_INC; fi
  if have cppcheck; then cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $C_INC $C_FILES; fi
fi
step "JavaScript lint v1"
JS_FILES=$(find wasm js tools \( -name '*.js' -o -name '*.mjs' \) 2>/dev/null | sort || true)
if [ -z "$JS_FILES" ]; then echo "No JavaScript files: no JavaScript lint"; fi
for f in $JS_FILES; do if have node; then node --check "$f"; fi; done
if [ -n "$(find wasm/js -name '*.js' 2>/dev/null || true)" ] && have tsc; then tsc -p tools/lint/tsconfig.lint.json; fi
step "JavaScript: build the wasm package and run the Node tests of wasm/"
need_js_tool() { command -v "$1" >/dev/null 2>&1 || { echo "FAILED: required tool $1 is missing"; exit 1; }; }
need_js_tool node
need_js_tool npm
need_js_tool cargo
rustup target list --installed 2>/dev/null | grep -qx wasm32-unknown-unknown || { echo "FAILED: required rust target wasm32-unknown-unknown is missing"; exit 1; }
bash wasm/build-npm.sh
cargo test --offline --locked $J -p ricemath-sht-wasm
node wasm/tests/replay.mjs
node wasm/tests/coverage.mjs
node --test wasm/tests/package.mjs
step "Python lint v1"
if have ruff; then ruff check --config tools/lint/ruff-baseline.toml $(find tools tests -name '*.py' | sort); fi
step "Python package lint and offline wheel tests"
cp LICENSE-MIT LICENSE-APACHE NOTICE python/
if have ruff; then ruff check python; fi
if have mypy; then mypy python/pyrmathsht; fi
python3 -I python/check.py
step "Java binding: javac -Xlint:all -Werror, tests, javadoc -Xdoclint:all"
if ! command -v javac >/dev/null 2>&1 || ! command -v javadoc >/dev/null 2>&1; then
  echo "STOP: javac and javadoc (JDK 22 or later) are not installed. The Java steps cannot run."; exit 1
fi
cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
case "$(uname -s)" in
  Darwin) JLIB="$PWD/target/release/libricemath_sht_capi.dylib" ;;
  MINGW*|MSYS*|CYGWIN*) JLIB="$PWD/target/release/ricemath_sht_capi.dll" ;;
  *) JLIB="$PWD/target/release/libricemath_sht_capi.so" ;;
esac
JOUT=$(mktemp -d)
JMAIN=$(find java/src/main/java -name '*.java' | sort)
JTEST=$(find java/src/test/java -name '*.java' | sort)
# shellcheck disable=SC2086
javac -Xlint:all -Werror --release 22 -d "$JOUT/main" $JMAIN
# shellcheck disable=SC2086
javac -Xlint:all -Werror --release 22 -cp "$JOUT/main" -d "$JOUT/test" $JTEST
for f in $JTEST; do
  c=$(basename "$f" .java)
  case "$c" in *Test) java --enable-native-access=ALL-UNNAMED -Dricemath.sht.lib="$JLIB" -cp "$JOUT/main:$JOUT/test" "com.ricemath.sht.$c" ;; esac
done
# shellcheck disable=SC2086
javadoc -Xdoclint:all -Werror -quiet -d "$JOUT/doc" $JMAIN

# Jar with the C library for this platform: the replay runs from the jar with no library property.
case "$(uname -s)-$(uname -m)" in
  Linux-x86_64) JPLAT=linux-x86_64 ;;
  Linux-aarch64|Linux-arm64) JPLAT=linux-aarch64 ;;
  Darwin-x86_64) JPLAT=macos-x86_64 ;;
  Darwin-arm64|Darwin-aarch64) JPLAT=macos-aarch64 ;;
  MINGW*-x86_64|MSYS*-x86_64|CYGWIN*-x86_64) JPLAT=windows-x86_64 ;;
  *) JPLAT=windows-aarch64 ;;
esac
mkdir -p "$JOUT/jar/native/$JPLAT"
cp "$JLIB" "$JOUT/jar/native/$JPLAT/"
jar --create --file "$JOUT/ricemath-sht.jar" -C "$JOUT/main" . -C "$JOUT/jar" .
for f in $JTEST; do
  c=$(basename "$f" .java)
  case "$c" in *Test) env -u RICEMATH_SHT_LIB java --enable-native-access=ALL-UNNAMED -cp "$JOUT/ricemath-sht.jar:$JOUT/test" "com.ricemath.sht.$c" ;; esac
done
# pom.xml: fields that Maven Central requires, and the version of Cargo.toml.
CARGO_VERSION=$(sed -n 's/^version = "\([^"]*\)"/\1/p' Cargo.toml | head -n 1)
python3 -I - "$CARGO_VERSION" <<'PY'
import sys
import xml.etree.ElementTree as ET
ns = {"m": "http://maven.apache.org/POM/4.0.0"}
root = ET.parse("java/pom.xml").getroot()
def text(tag):
    node = root.find("m:" + tag, ns)
    return node.text.strip() if node is not None and node.text else ""
for tag in ("groupId", "artifactId", "version", "name", "description", "url"):
    assert text(tag), "pom.xml lacks " + tag
assert text("groupId") == "com.ricemath" and text("artifactId") == "ricemath-sht"
assert text("version") == sys.argv[1], "pom.xml version differs from Cargo.toml"
assert len(root.findall("m:licenses/m:license", ns)) == 2, "pom.xml needs two licences"
assert root.find("m:developers/m:developer", ns) is not None, "pom.xml lacks a developer"
assert root.find("m:scm/m:url", ns) is not None, "pom.xml lacks scm"
assert root.find("m:dependencies", ns) is None, "pom.xml has a dependency"
PY

step "C# binding: dotnet build (warnings are errors), dotnet format, tests"
if ! command -v dotnet >/dev/null 2>&1; then
  echo "STOP: dotnet (the .NET 10 SDK) is not installed. The C# steps cannot run."; exit 1
fi
cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
bash csharp/tests/run.sh
bash csharp/tests/package.sh
bash csharp/pack.sh

step "R package install and header tests"
if have R && have Rscript; then
  if Rscript -e 'quit(status = if (requireNamespace("testthat", quietly = TRUE)) 0 else 1)'; then
    cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
    bash r/check.sh
  else
    echo "MISSING TOOL: R package testthat"; exit 1
  fi
fi
step "Fortran package build and tests"
if have gfortran && have fpm; then
  cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
  bash fortran/check.sh
fi
step "COBOL binding build and tests (GnuCOBOL 3 or later)"
cobc_tool() { command -v "$1" >/dev/null 2>&1 || { echo "FAILED: required tool $1 is missing"; exit 1; }; }
cobc_tool cobc
cobc_tool gcc
cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
bash cobol/check.sh
step "shell lint v1"
for f in $(find tools -name '*.sh' | sort); do bash -n "$f"; done

step "cargo test"
cargo test --offline --locked $J --workspace

step "package test: the crate package is tested as the user gets it (no python3, node, git)"
pkg_tmp=$(python3 -I -c 'import tempfile; print(tempfile.mkdtemp(prefix="sht-package-"))')
pkg_bin="$pkg_tmp/bin"
pkg_out="$pkg_tmp/test.log"
mkdir -p "$pkg_bin" "$pkg_tmp/unpacked"
for tool in cargo rustc cc gcc ld as ar; do
  if tool_path=$(command -v "$tool"); then ln -s "$tool_path" "$pkg_bin/$tool"; fi
done
for tool in python3 node git; do
  printf '#!/bin/sh\necho "%s is not available in the package test" >&2\nexit 127\n' "$tool" > "$pkg_bin/$tool"
  chmod +x "$pkg_bin/$tool"
done
cargo package --no-verify --allow-dirty --offline $J --config "patch.crates-io.ricemath-core.path='$GATE_ROOT/vendor/generated/num-core'"
# Select this package and version; binding archives can share the same prefix.
pkg_crate=$(python3 -I -c 'import tomllib; p = tomllib.load(open("Cargo.toml", "rb"))["package"]; print("target/package/" + p["name"] + "-" + p["version"] + ".crate")' )
if [ ! -f "$pkg_crate" ]; then echo "FAILED: expected package archive $pkg_crate"; exit 1; fi
python3 -I -c 'import sys, tarfile; tarfile.open(sys.argv[1]).extractall(sys.argv[2])' "$pkg_crate" "$pkg_tmp/unpacked"
pkg_dirs=("$pkg_tmp"/unpacked/ricemath-sht-*)
pkg_status=0
# The crate package omits repository tools, so test it outside repository mode.
(cd "${pkg_dirs[0]}" && PATH="$pkg_bin" RICEMATH_REPO_TESTS=0 CARGO_HOME="${CARGO_HOME:-$HOME/.cargo}" CARGO_TARGET_DIR="$GATE_ROOT/target/package-test" \
  cargo test --offline $J --config "patch.crates-io.ricemath-core.path='$GATE_ROOT/vendor/generated/num-core'") > "$pkg_out" 2>&1 || pkg_status=$?
if [ "$pkg_status" -ne 0 ]; then cat "$pkg_out"; python3 -I -c 'import shutil, sys; shutil.rmtree(sys.argv[1], ignore_errors=True)' "$pkg_tmp"; echo "FAILED: package tests"; exit 1; fi
pkg_sum=$(python3 -I -c '
import re, sys
n = sum(int(m) for m in re.findall(r"^test result: ok\. (\d+) passed", open(sys.argv[1]).read(), re.M))
print(n)' "$pkg_out")
echo "package tests passed: $pkg_sum"
python3 -I -c 'import shutil, sys; shutil.rmtree(sys.argv[1], ignore_errors=True)' "$pkg_tmp"
if [ "$pkg_sum" -eq 0 ]; then echo "FAILED: no package test ran"; exit 1; fi

step "validation report is made again and equals docs/validation-report.json"
mkdir -p target
cargo run --offline --locked $J --release --example validation_report -- target/validation-report.json
cmp docs/validation-report.json target/validation-report.json

step "cargo test --no-default-features (no_std mode on the host)"
cargo test --offline --locked $J --no-default-features

step "cargo doc, warnings are errors"
RUSTDOCFLAGS="-D warnings" cargo doc --offline --locked $J --workspace --no-deps

step "no_std build for a microcontroller target (thumbv7em-none-eabihf)"
if rustup target list --installed 2>/dev/null | grep -qx thumbv7em-none-eabihf; then
  cargo build --offline --locked $J --no-default-features --target thumbv7em-none-eabihf
else
  echo "MISSING TOOL: rust target thumbv7em-none-eabihf"; exit 1
fi

step "Excel: functions.json matches the JSDoc"
if [ -f excel/tools/addin.mjs ] && have node; then node excel/tools/addin.mjs functions-json --check; else echo "MISSING TOOL: node or excel/tools/addin.mjs"; exit 1; fi
step "Excel: tsc --strict --noEmit"
if have tsc; then
  tsc -p excel/tsconfig.json --noEmit
  if [ -d "$JS_TOOLS/node_modules/@types/node" ]; then
    tsc --noEmit --strict --erasableSyntaxOnly --noUncheckedIndexedAccess --verbatimModuleSyntax --allowImportingTsExtensions --module nodenext --target es2022 --skipLibCheck --types node --typeRoots "$JS_TOOLS/node_modules/@types" excel/tests/*.test.ts
  fi
fi
step "Excel: eslint (typescript-eslint strict) and prettier --check"
if have eslint && [ -d "$JS_TOOLS/node_modules/typescript-eslint" ]; then
  eslint --config excel/eslint.config.mjs --max-warnings 0 excel/src excel/tests
else
  echo "MISSING TOOL: typescript-eslint under $JS_TOOLS"; exit 1
fi
if have prettier; then prettier --config excel/package.json --check excel; fi
if grep -rnE 'eslint-disable' excel --include='*.ts' --include='*.mjs' | grep -vE 'eslint-disable-next-line [@a-z/-]+ -- .+'; then
  echo "eslint-disable without a rule and a reason"; exit 1
fi
step "Excel: manifest check"
if [ -f excel/manifest.xml ] && have node; then node excel/tools/addin.mjs check-manifest; else echo "MISSING TOOL: node or excel/manifest.xml"; exit 1; fi
step "Excel: custom functions under Node over the wasm module"
if have node && rustup target list --installed 2>/dev/null | grep -qx wasm32-unknown-unknown; then
  cargo build --offline --locked $J --release --target wasm32-unknown-unknown -p ricemath-sht-wasm
  RICEMATH_SHT_WASM="$PWD/target/wasm32-unknown-unknown/release/ricemath_sht_wasm.wasm" node --experimental-strip-types --test excel/tests/*.test.ts
else
  echo "MISSING TOOL: node or the rust target wasm32-unknown-unknown"; exit 1
fi
step "Excel: add-in build"
if [ -f excel/tools/addin.mjs ] && have tsc; then node excel/tools/addin.mjs build target/excel/dist; else echo "MISSING TOOL: tsc or excel/tools/addin.mjs"; exit 1; fi

need_tool() { command -v "$1" >/dev/null 2>&1 || { echo "FAILED: required tool $1 is missing"; exit 1; }; }
perl_files() { find perl -type f \( -name '*.pm' -o -name '*.t' -o -name '*.pl' -o -name Makefile.PL \) | sort; }

step "Perl: perl -c and podchecker (perl/)"
need_tool perl
need_tool podchecker
while IFS= read -r f; do
  perl -Iperl/lib -c "$f"
done < <(perl_files)
while IFS= read -r f; do
  pc_rc=0
  pc_out=$(podchecker -warnings -warnings "$f" 2>&1) || pc_rc=$?
  if [ "$pc_rc" -ne 0 ] || printf '%s\n' "$pc_out" | grep -q '^\*\*\* \(ERROR\|WARNING\)'; then
    printf '%s\n' "$pc_out"; echo "FAILED: podchecker on $f"; exit 1
  fi
done < <(find perl -type f -name '*.pm' | sort)

step "Perl: perlcritic severity 3 with perl/.perlcriticrc"
need_tool perlcritic
while IFS= read -r f; do
  if grep -nE '## *no critic' "$f" | grep -vE '## *no critic \([A-Za-z:]+(, *[A-Za-z:]+)*\) -- .+'; then
    echo "FAILED: a no critic line in $f needs a named policy and a reason"; exit 1
  fi
  perlcritic --profile perl/.perlcriticrc "$f"
done < <(perl_files)

step "Perl: perltidy -st shows no change"
need_tool perltidy
while IFS= read -r f; do
  perltidy --profile=perl/.perltidyrc -st "$f" | diff -u "$f" -
done < <(perl_files)

step "Perl: tests under prove"
for m in FFI::Platypus=2.00 Test2::V0; do
  perl -M"$m" -e1 2>/dev/null || { echo "FAILED: required Perl module ${m%%=*} is missing"; exit 1; }
done
cargo build --offline --locked $J --release -p ricemath-sht-capi
mkdir -p target/perl
cargo run --offline --locked $J --quiet -p ricemath-sht-wasm --example fixture_results > target/perl/fixture_results.tsv
RICEMATH_SHT_LIB="$PWD/target/release/libricemath_sht_capi.so" RICEMATH_SHT_RESULTS="$PWD/target/perl/fixture_results.tsv" prove -I perl/lib -r perl/t

XLL_CC=x86_64-w64-mingw32-gcc
XLL_TARGET=x86_64-pc-windows-gnu
xll_need() { command -v "$1" >/dev/null 2>&1 || { echo "FAILED: required tool $1 is missing (XLL steps)"; exit 1; }; }
xll_need_target() {
  rustup target list --installed 2>/dev/null | grep -qx "$XLL_TARGET" || { echo "FAILED: required Rust target $XLL_TARGET is missing (XLL steps)"; exit 1; }
}
XLL_FLAGS="-std=c11 -O2 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -Icapi/include -Iexcel-xll/src"
XLL_LIB="target/$XLL_TARGET/release/libricemath_sht_capi.a"

step "XLL: capi static library (windows-gnu)"
xll_need cargo
xll_need_target
cargo build --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-sht-capi

step "XLL: cross build with -Werror"
xll_need "$XLL_CC"
mkdir -p target/xll
NATIVE=$(cargo rustc --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-sht-capi --lib --crate-type staticlib -- --print native-static-libs 2>&1 | sed -n 's/.*native-static-libs: //p' | tail -n 1)
if [ -z "$NATIVE" ]; then NATIVE="-lkernel32 -ladvapi32 -lntdll -luserenv -lws2_32 -lbcrypt"; fi
$XLL_CC $XLL_FLAGS -shared -static-libgcc excel-xll/src/xll.c "$XLL_LIB" $NATIVE -o target/xll/ricemath_sht.xll
$XLL_CC $XLL_FLAGS -static-libgcc excel-xll/tests/harness.c "$XLL_LIB" $NATIVE -o target/xll/harness.exe

step "XLL: clang-tidy and cppcheck"
xll_need clang-tidy
xll_need cppcheck
MINGW_INC=$(echo | "$XLL_CC" -E -Wp,-v -xc - 2>&1 >/dev/null | sed -n 's/^ \(\/.*mingw.*\)$/-isystem \1/p' | { grep -v '/lib/gcc/' || true; } | tr '\n' ' ')
clang-tidy --config-file=excel-xll/.clang-tidy --quiet excel-xll/src/xll.c excel-xll/tests/harness.c -- --target=x86_64-w64-mingw32 -std=c11 -Icapi/include -Iexcel-xll/src $MINGW_INC
cppcheck --platform=win64 --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c11 --quiet -Icapi/include -Iexcel-xll/src excel-xll/src/xll.c excel-xll/tests/harness.c

step "XLL: UDF harness under wine"
xll_need wine
cargo run --offline --locked $J --quiet -p ricemath-sht-wasm --example fixture_results > target/xll/fixture_results.tsv
mkdir -p target/xll/wine target/xll/run
XDG_RUNTIME_DIR="$PWD/target/xll/run" TMPDIR="$PWD/target/xll/run" WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" wine target/xll/harness.exe target/xll/ricemath_sht.xll target/xll/fixture_results.tsv tests/fixtures

export GOTOOLCHAIN=local GOPROXY=off GOWORK=off GOFLAGS=

have_go() {
  if command -v go >/dev/null 2>&1; then return 0; fi
  printf 'MISSING TOOL: go (%s)\n' "$1"
  exit 1
}

if have_go "Go build, vet, standard library only"; then
  step "Go: build, vet, standard library only (go/)"
  test ! -e go/go.sum
  ! grep -q '^require' go/go.mod
  (cd go && go build ./... && go vet ./...)
fi

if have_go "gofumpt and goimports"; then
  step "Go: gofumpt -l and goimports -l print nothing"
  for tool in gofumpt goimports; do
    if ! command -v "$tool" >/dev/null 2>&1; then
      printf 'MISSING TOOL: %s\n' "$tool"; exit 1
    else
      out=$("$tool" -l go)
      if [ -n "$out" ]; then printf '%s\n' "$out"; exit 1; fi
    fi
  done
fi

if have_go "staticcheck and golangci-lint"; then
  step "Go: staticcheck and golangci-lint"
  if command -v staticcheck >/dev/null 2>&1; then (cd go && staticcheck ./...); else printf 'MISSING TOOL: staticcheck\n'; exit 1; fi
  if command -v golangci-lint >/dev/null 2>&1; then (cd go && golangci-lint run ./...); else printf 'MISSING TOOL: golangci-lint\n'; exit 1; fi
fi

if have_go "Go tests"; then
  step "Go: tests with the race detector, benchmarks once"
  if command -v cc >/dev/null 2>&1; then
    (cd go && CGO_ENABLED=1 go test -race -count=1 ./... && CGO_ENABLED=1 go test -run '^$' -bench . -benchtime 1x ./...)
  else
    printf 'MISSING TOOL: cc\n'; exit 1
  fi
fi

if have_go "Go cross builds"; then
  step "Go: cross builds linux/arm64 darwin/arm64 windows/amd64 js/wasm, big-endian linux/s390x"
  for pair in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
    (cd go && CGO_ENABLED=0 GOOS="${pair%/*}" GOARCH="${pair#*/}" go build ./...)
  done
  (cd go && CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...)
fi

ADA_OBJ_DIR="$PWD/target/ada"
export PATH ADA_OBJ_DIR
GPR_PROJECT_PATH="/usr/share/gpr:/usr/lib/gnat/gpr${GPR_PROJECT_PATH:+:$GPR_PROJECT_PATH}"
export GPR_PROJECT_PATH

step "Ada: required tools (gnat, gprbuild, gnatformat, gnatcheck, gnatprove, AUnit)"
for tool in gnat gprbuild gnatformat gnatcheck gnatprove; do need_tool "$tool"; done
aunit_found=no
IFS=: read -r -a ada_gpr_dirs <<< "$GPR_PROJECT_PATH"
for d in "${ada_gpr_dirs[@]}"; do if [ -f "$d/aunit.gpr" ]; then aunit_found=yes; fi; done
[ "$aunit_found" = yes ] || { echo "FAILED: required tool AUnit (aunit.gpr) is missing"; exit 1; }

step "Ada: build with warnings as errors (ada/)"
mkdir -p "$ADA_OBJ_DIR"
gprbuild -q -p -P ada/ricemath_sht.gpr

step "Ada: gnatformat --check"
gnatformat --check -P ada/ricemath_sht.gpr
gnatformat --check -P ada/tests/ricemath_sht_tests.gpr

step "Ada: gnatcheck (no goto, no abort, no recursion, complexity at most 20)"
GNATCHECK_OUT="$ADA_OBJ_DIR/gnatcheck.out"
GNATCHECK_LOG="$ADA_OBJ_DIR/gnatcheck.log"
rm -f "$GNATCHECK_OUT"
if ! gnatcheck -q -P ada/ricemath_sht.gpr -rules -from="$PWD/ada/gnatcheck.rules" >"$GNATCHECK_LOG" 2>&1; then
  echo "gnatcheck failed. Findings (file:line:column, rule) from $GNATCHECK_OUT:"
  if [ -f "$GNATCHECK_OUT" ] && grep -E '[^[:space:]]+:[0-9]+:[0-9]+:' "$GNATCHECK_OUT"; then
    :
  else
    echo "no finding line with a file, a line and a column in $GNATCHECK_OUT"
    echo "gnatcheck output:"
    cat "$GNATCHECK_LOG"
  fi
  exit 1
fi

step "Ada: gnatprove level 2, silver, on the SPARK units"
gnatprove -P ada/ricemath_sht.gpr --level=2 --mode=silver --warnings=error

step "Ada: AUnit tests for Float and Long_Float"
gprbuild -q -p -P ada/tests/ricemath_sht_tests.gpr
ADA_VERSION=$(sed -n 's/^version = "\([^"]*\)"/\1/p' Cargo.toml | head -n 1)
"$ADA_OBJ_DIR/tests/test_main" "$ADA_VERSION"

step "MATLAB: generated files match the C header"
python3 -I tools/matlab/gen_mex.py --check

step "MATLAB: miss_hit mh_style, mh_lint, mh_metric --ci (matlab/)"
if grep -rnE 'mh:ignore_style' matlab --include='*.m' | grep -v -- ' -- [^ ]'; then
  echo "FAILED: mh:ignore_style without a reason"; exit 1
fi
if grep -rnE 'pragma Justify' matlab --include='*.m' | grep -vE 'pragma Justify\([^,]+,[^,]+,[^)]*"[^"]+"\)'; then
  echo "FAILED: pragma Justify without a reason"; exit 1
fi
need_tool mh_style
need_tool mh_lint
need_tool mh_metric
mh_style matlab
mh_lint matlab
mh_metric --ci matlab

step "MATLAB: MEX gateway C lint"
need_tool mkoctfile
need_tool gcc
need_tool clang-tidy
need_tool cppcheck
OCT_INC=$(mkoctfile -p OCTINCLUDEDIR)
M_INC="-Icapi/include -Imatlab/src -Imatlab/generated"
gcc -std=c99 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $M_INC -isystem "$OCT_INC" -c matlab/src/mex_core.c -o /dev/null
clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet matlab/src/mex_core.c -- -std=c99 $M_INC -isystem "$OCT_INC"
cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $M_INC --suppress='*:'"$OCT_INC"'/*' matlab/src/mex_core.c

step "MATLAB: mkoctfile --mex build and Octave tests"
need_tool octave
need_tool mkoctfile
cargo build --offline --locked $J --release -p ricemath-sht-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -O2 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_sht_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_sht_mex.mex
cargo run --offline --locked $J --quiet -p ricemath-sht-wasm --example fixture_results > target/matlab/fixture_results.tsv
RICEMATH_SHT_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"

step "Kotlin package tests"
if [ -f kotlin/gate.sh ]; then bash kotlin/gate.sh; else echo "Kotlin: no kotlin/gate.sh, the package is in preparation"; fi

step "PHP package tests"
if [ -f php/gate.sh ]; then bash php/gate.sh; else echo "PHP: no php/gate.sh, the package is in preparation"; fi

step "Swift package tests"
if [ -f swift/gate.sh ]; then bash swift/gate.sh; else echo "Swift: no swift/gate.sh, the package is in preparation"; fi

step "Visual Basic package tests"
if [ -f vb/gate.sh ]; then bash vb/gate.sh; else echo "Visual Basic: no vb/gate.sh, the package is in preparation"; fi

# A step of a task is a file of its own: tools/gate.d/NN-WRITER.sh, in the order of the numbers. It runs in a shell of its own.
for part in tools/gate.d/[0-9][0-9]-*.sh; do
    [ -f "$part" ] || continue
    (. "./$part")
done
printf '\nGATE GREEN\n'
