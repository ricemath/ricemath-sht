# Sourced by tools/gate.sh. require_tools NAME...: print "MISSING TOOL: NAME" for each program
# that is not on PATH, all at one time, and return 1 when one or more are missing.
require_tools() {
  local missing=0 tool
  for tool in "$@"; do
    if ! command -v "$tool" >/dev/null 2>&1; then
      echo "MISSING TOOL: $tool"
      missing=1
    fi
  done
  return "$missing"
}
