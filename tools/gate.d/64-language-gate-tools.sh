# Check that language gates fail clearly when their required tool is missing.
BIN="$PWD/target/language-gate-tools/bin"
mkdir -p "$BIN"
for name in bash dirname readlink; do
  ln -sf "$(command -v "$name")" "$BIN/$name"
done

for entry in 'kotlin kotlinc' 'php php' 'swift swift' 'vb dotnet'; do
  read -r folder tool <<< "$entry"
  script="$PWD/$folder/gate.sh"
  if output=$(PATH="$BIN" bash "$script" 2>&1); then
    status=0
  else
    status=$?
  fi
  if [ "$status" -ne 1 ] || ! grep -Fxq "MISSING TOOL: $tool" <<< "$output"; then
    printf 'Language gate check failed for %s (status %s):\n%s\n' "$folder" "$status" "$output" >&2
    exit 1
  fi
  if grep -Eq 'S[K]IPPED' "$script"; then
    printf 'Language gate check failed for %s: skipped check text remains\n' "$folder" >&2
    exit 1
  fi
done

echo 'Language gate missing-tool checks passed'
