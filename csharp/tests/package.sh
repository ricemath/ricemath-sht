#!/usr/bin/env bash
# Pack RiceMath.Sht for this platform into target/csharp/pkg, then run the replay against that package.
# The restore uses only that folder, and no library variable is set. It needs the C library in target/release.
# The workflow sets NATIVE_STAGE to a folder with one subfolder for each runtime id.
set -euo pipefail
cd "$(dirname "$0")/../.."
if ! command -v dotnet >/dev/null 2>&1; then
  echo "STOP: dotnet (the .NET 10 SDK) is not installed. The C# steps cannot run."; exit 1
fi
version=$(sed -n 's/^version = "\([^"]*\)"/\1/p' Cargo.toml | head -n 1)
case "$(uname -s)" in
  Darwin) FILE=libricemath_sht_capi.dylib; OS=osx ;;
  MINGW*|MSYS*|CYGWIN*) FILE=ricemath_sht_capi.dll; OS=win ;;
  *) FILE=libricemath_sht_capi.so; OS=linux ;;
esac
case "$(uname -m)" in
  arm64|aarch64|ARM64) ARCH=arm64 ;;
  *) ARCH=x64 ;;
esac
RID="$OS-$ARCH"
STAGE="${NATIVE_STAGE:-$PWD/target/csharp/native}"
if [ -z "${NATIVE_STAGE:-}" ]; then
  mkdir -p "$STAGE"
  find "$STAGE" -mindepth 1 -delete
  mkdir -p "$STAGE/$RID/native"
  cp "target/release/$FILE" "$STAGE/$RID/native/$FILE"
fi
PKG="$PWD/target/csharp/pkg"
mkdir -p "$PKG"
find "$PKG" -mindepth 1 -delete
mkdir -p "$PWD/target/csharp/packages"
find "$PWD/target/csharp/packages" -mindepth 1 -delete
export DOTNET_CLI_TELEMETRY_OPTOUT=1 DOTNET_NOLOGO=1 NUGET_PACKAGES="$PWD/target/csharp/packages"
unset RICEMATH_SHT_LIB
dotnet pack csharp/src/RiceMath.Sht.csproj -c Release -nologo -v q -p:NativeDir="$STAGE" -o "$PKG"
test -f "$PKG/RiceMath.Sht.$version.nupkg" || { echo "ERROR: the package version differs from Cargo.toml ($version)"; exit 1; }
python3 - "$PKG/RiceMath.Sht.$version.nupkg" "$version" "$RID" "$FILE" <<'PY'
import re, sys, zipfile
z = zipfile.ZipFile(sys.argv[1])
names = z.namelist()
spec = z.read([n for n in names if n.endswith(".nuspec")][0]).decode()
def tag(t):
    m = re.search("<" + t + r"[^>]*>([^<]*)</" + t + ">", spec)
    assert m and m.group(1).strip(), "nuspec lacks " + t
    return m.group(1).strip()
assert tag("id") == "RiceMath.Sht"
assert tag("version") == sys.argv[2], "package version differs from Cargo.toml"
for t in ("description", "projectUrl"):
    tag(t)
assert re.search(r'<license type="expression">MIT OR Apache-2.0</license>', spec), "licence"
assert re.search(r"<readme>README.md</readme>", spec), "readme"
assert re.search(r'<repository [^>]*url="https://github.com/[^"]+"', spec), "repository"
assert "<dependency " not in spec, "package has a dependency"
assert "runtimes/%s/native/%s" % (sys.argv[3], sys.argv[4]) in names, "native file missing"
assert "README.md" in names
assert any(n.endswith("RiceMath.Sht.xml") for n in names), "XML documentation missing"
PY
dotnet restore csharp/tests-package/RiceMath.Sht.PackageTests.csproj -nologo -v q -p:RestoreSources="$PKG" -p:PackageVersion="$version"
dotnet build csharp/tests-package/RiceMath.Sht.PackageTests.csproj --no-restore -nologo -v q -p:PackageVersion="$version"
dotnet target/csharp/bin/RiceMath.Sht.PackageTests/Debug/net10.0/RiceMath.Sht.PackageTests.dll
