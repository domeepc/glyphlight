#!/usr/bin/env bash
# Checks every package in a Cargo.lock against OSV, which holds the RustSec advisories and the known malware, then lists
# what in the downloaded sources deserves a look by eye. Needs curl and jq.
# Usage: tools/vet.sh [Cargo.lock]. Fails on any advisory not accepted below.
set -euo pipefail

# Accepted, each with its reason. Look again when the crate that brings it in is updated.
# 0192: ttf-parser is unmaintained; it reads only the fonts built into the crate.
# 0574 to 0582: heapless 0.8 is unsound in parts that rstar does not call (it uses binary_heap alone), and parry3d calls
# rstar only to cut meshes into each other, which this engine never does.
accepted=$(jq -n '[192, range(574; 583)] | map("RUSTSEC-2026-0\(.)")')

lock=${1:-$(dirname "$0")/../Cargo.lock}
# Only registry packages have a source line; our own crate has none.
packages=$(awk -F'"' '/^name/{n=$2} /^version/{v=$2} /^source/{print n, v}' "$lock")
query=$(jq -Rn '{queries: [inputs | split(" ") | {package: {name: .[0], ecosystem: "crates.io"}, version: .[1]}]}' <<<"$packages")
answer=$(curl -sSf https://api.osv.dev/v1/querybatch -d "$query")
[ "$(jq '.results | length' <<<"$answer")" = "$(wc -l <<<"$packages")" ] || { echo "OSV did not answer for every package" >&2; exit 2; }
found=$(jq -r --argjson q "$query" --argjson ok "$accepted" '.results | to_entries[] | .key as $i
  | (.value.vulns // [])[] | select(.id | IN($ok[]) | not)
  | "\($q.queries[$i].package.name) \($q.queries[$i].version) \(.id)"' <<<"$answer")

echo "Read by eye when new (build scripts, macros, binaries, and mentions of network, processes or home):"
while read -r name version; do
  for dir in "${CARGO_HOME:-$HOME/.cargo}"/registry/src/*/"$name-$version"; do
    [ -d "$dir" ] || continue
    notes=""
    [ -f "$dir/build.rs" ] && notes+=" build.rs"
    grep -q '^proc-macro = true' "$dir/Cargo.toml" && notes+=" proc-macro"
    [ -n "$(find "$dir" -type f \( -name '*.so' -o -name '*.dll' -o -name '*.a' -o -name '*.lib' -o -name '*.exe' \) -print -quit)" ] && notes+=" binaries"
    calls=$(grep -rlE 'std::net|TcpStream|UdpSocket|Command::new|home_dir|\.ssh' "$dir" --include='*.rs' | grep -vE '/(tests|examples|benches)/' | sed "s|$dir/||" | head -3 | paste -sd, || true)
    [ -n "$calls" ] && notes+=" calls:$calls"
    [ -n "$notes" ] && echo "  $name $version:$notes"
  done
done <<<"$packages"

if [ -n "$found" ]; then echo "ADVISORIES:"; echo "$found"; exit 1; fi
echo "$(wc -l <<<"$packages") packages, no advisory that is not accepted."
