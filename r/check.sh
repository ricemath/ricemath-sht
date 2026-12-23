#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
export RICEMATH_SHT_ROOT="$PWD"
build=$(mktemp -d)
# Build in a temporary copy so installed objects never enter the source package.
cp -R r "$build/package"
mkdir -p "$build/library"
R CMD INSTALL --no-multiarch --library="$build/library" "$build/package"
gcc -std=c99 -Wall -Wextra -Werror -I capi/include r/tests/oracle.c target/release/libricemath_sht_capi.a -ldl -lpthread -lm -o "$build/oracle"
export SHT_ORACLE="$build/oracle"
export SHT_FIXTURES="$PWD/tests/fixtures/values.tsv"
export R_LIBS="$build/library${R_LIBS:+:$R_LIBS}"
Rscript -e 'tools::Rd2ex("r/man/ricemathsht.Rd", out = file.path(tempdir(), "sht-examples.R")); library(ricemathsht); source(file.path(tempdir(), "sht-examples.R"))'
Rscript -e 'stopifnot(requireNamespace("ricemathsht", quietly=TRUE)); testthat::test_dir("r/tests/testthat", stop_on_failure=TRUE)'
