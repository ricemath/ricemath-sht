step "Descriptions for assistants: entries, examples, word search"
ASSIST=$(mktemp -d)
cp -R python/pyrmathsht "$ASSIST/pyrmathsht"
mkdir -p "$ASSIST/pyrmathsht/_lib"
cp target/release/libricemath_sht_capi.* "$ASSIST/pyrmathsht/_lib/"
PYTHONPATH="$ASSIST" python3 tools/check_assistant.py pyrmathsht --self-test
PYTHONPATH="$ASSIST" python3 tools/check_assistant.py pyrmathsht
