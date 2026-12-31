step "Examples of daily work: run each one and compare its output"
python3 -I tools/check_examples.py --self-test
for name in $(python3 -I tools/check_examples.py --list); do
  test -f "examples/$name.rs"
  cargo run --offline --locked --quiet --example "$name" > "target/example-$name.out"
  python3 -I tools/check_examples.py --show "$name" | diff - "target/example-$name.out"
done
