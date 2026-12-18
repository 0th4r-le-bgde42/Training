#!/usr/bin/env bash
# Usage : ./check.sh                 (tout)
#         ./check.sh r00             (un module)
#         ./check.sh r00/ex03        (un exercice)
cd "$(dirname "$0")" || exit 1

targets=()
if [ $# -eq 0 ]; then
  targets=(r0[0-8]/ex* r09/minigrep bonus/*)
else
  for a in "$@"; do
    a="${a%/}"
    if [ -f "$a/Cargo.toml" ]; then targets+=("$a");
    else targets+=("$a"/ex*); fi
  done
fi

RED=$'\033[31m'; GRN=$'\033[32m'; RST=$'\033[0m'
pass=0; fail=0

for d in "${targets[@]}"; do
  [ -f "$d/Cargo.toml" ] || continue
  pkg=$(grep -m1 '^name' "$d/Cargo.toml" | cut -d'"' -f2)
  reason=""

  if grep -rnE 'unsafe|\.unwrap\(|\.expect\(|#!?\[allow|todo!\(|unimplemented!\(' "$d/src" >/tmp/forbidden.$$ 2>&1; then
    reason="code interdit (unsafe/unwrap/expect/allow/todo!) :"$'\n'"$(cat /tmp/forbidden.$$)"
  elif ! out=$(cargo fmt -p "$pkg" -- --check 2>&1); then
    reason="cargo fmt --check"$'\n'"$out"
  elif ! out=$(cargo clippy -p "$pkg" -q -- -D warnings 2>&1); then
    reason="cargo clippy"$'\n'"$out"
  elif ! out=$(cargo test -p "$pkg" -q 2>&1); then
    reason="cargo test"$'\n'"$out"
  fi
  rm -f /tmp/forbidden.$$

  if [ -z "$reason" ]; then
    echo "${GRN}[ OK ]${RST} $d"; pass=$((pass+1))
  else
    echo "${RED}[ KO ]${RST} $d"; echo "$reason" | head -n 25 | sed 's/^/       /'
    fail=$((fail+1))
  fi
done

echo
echo "Résultat : $pass OK, $fail KO"
[ "$fail" -eq 0 ]
