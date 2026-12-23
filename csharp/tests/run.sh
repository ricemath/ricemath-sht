#!/usr/bin/env bash
# Build and run the C# tests from the repository root. It needs the C library built in target/release.
set -euo pipefail
cd "$(dirname "$0")/../.."
if ! command -v dotnet >/dev/null 2>&1; then
  echo "STOP: dotnet (the .NET 10 SDK) is not installed. The C# steps cannot run."; exit 1
fi
case "$(uname -s)" in
  Darwin) LIB="$PWD/target/release/libricemath_sht_capi.dylib" ;;
  MINGW*|MSYS*|CYGWIN*) LIB="$PWD/target/release/ricemath_sht_capi.dll" ;;
  *) LIB="$PWD/target/release/libricemath_sht_capi.so" ;;
esac
export DOTNET_CLI_TELEMETRY_OPTOUT=1 DOTNET_NOLOGO=1
# The restore uses no package source: the projects need no package.
dotnet restore csharp/tests/RiceMath.Sht.Tests.csproj -nologo -v q -p:RestoreSources=
dotnet build csharp/tests/RiceMath.Sht.Tests.csproj --no-restore -nologo -v q
dotnet format csharp/src/RiceMath.Sht.csproj --verify-no-changes --no-restore
dotnet format csharp/tests/RiceMath.Sht.Tests.csproj --verify-no-changes --no-restore
RICEMATH_SHT_LIB="$LIB" dotnet target/csharp/bin/RiceMath.Sht.Tests/Debug/net10.0/RiceMath.Sht.Tests.dll
