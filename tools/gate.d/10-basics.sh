step "Repository basics: files, versions, workflows, links, words, package"
python3 -I tools/check_basics.py --self-test
python3 -I tools/check_basics.py

step "Parts list and pkg-config file of the C library"
if have gcc && have pkg-config; then
  cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
  PKG_TMP=$(mktemp -d)
  python3 -I tools/make_sbom.py ricemath-sht-capi "$PKG_TMP/capi.cdx.json"
  test -s "$PKG_TMP/capi.cdx.json"
  mkdir -p "$PKG_TMP/include" "$PKG_TMP/lib"
  cp capi/include/*.h "$PKG_TMP/include/"
  cp target/release/libricemath_sht_capi.so "$PKG_TMP/lib/"
  python3 -I tools/c_pkg_config.py "$PKG_TMP" ricemath_sht_capi
  PKG_CONFIG_PATH="$PKG_TMP/lib/pkgconfig" pkg-config --exists ricemath_sht_capi
  # shellcheck disable=SC2046
  gcc -std=c99 capi/tests/example.c $(PKG_CONFIG_PATH="$PKG_TMP/lib/pkgconfig" pkg-config --cflags --libs ricemath_sht_capi) -o "$PKG_TMP/example"
  test "$(LD_LIBRARY_PATH="$PKG_TMP/lib" "$PKG_TMP/example")" = "index=4"
else
  echo "MISSING TOOL: gcc or pkg-config"; exit 1
fi
