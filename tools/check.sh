#!/usr/bin/env bash
# All that must be clean after a change. Says only what fails, so that agents need not read what passed.
cd "$(dirname "$0")/.." || exit 1
bad=0
step() {
    local out
    out=$("${@:2}" 2>&1) || { bad=1; echo "FAILED: $1"; tail -n 40 <<< "$out"; }
}
step fmt cargo fmt --check
step clippy cargo clippy -q --locked --all-targets -- -D warnings
step tests cargo test -q --locked
if command -v cbindgen > /dev/null; then
    # Its output is a hundred lines of warnings, whatever the result.
    cbindgen --config cbindgen.toml --output include/glyphlight.h --verify 2> /dev/null > /dev/null ||
        { bad=1; echo "FAILED: include/glyphlight.h is stale, run cbindgen"; }
else
    echo "Not checked: the C header, cbindgen is not installed"
fi
if command -v graphify > /dev/null; then step graph graphify update .; fi
[ $bad = 0 ] && echo clean
exit $bad
