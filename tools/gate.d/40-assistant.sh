step "Descriptions for assistants: entries, examples, word search"
cp target/release/libricemath_sht_capi.* python/pyrmathsht/_lib/ 2>/dev/null || { mkdir -p python/pyrmathsht/_lib && cp target/release/libricemath_sht_capi.* python/pyrmathsht/_lib/; }
PYTHONPATH=python python3 -I tools/check_assistant.py pyrmathsht --self-test
PYTHONPATH=python python3 -I tools/check_assistant.py pyrmathsht
