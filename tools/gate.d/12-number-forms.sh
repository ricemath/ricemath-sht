step "Number forms: f64, f32, uncertain, ratio and integer"
python3 -I tools/gen_number_forms.py --check --complete
python3 -I tools/gen_capi_number_forms.py --check
<<<<<<< HEAD
python3 -I tools/gen_wasm_number_forms.py --check
node --test wasm/tests/number_forms.mjs
=======
python3 -I tools/gen_python_number_forms.py --check
>>>>>>> d6e98122fad7fe4aafc16a51ce4d1bc9c3e03878
