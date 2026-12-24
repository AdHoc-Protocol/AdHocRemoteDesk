#!/bin/sh
# Fetches a file of the library of encryption, or checks one, against the SHA-256 in host/adhoc-crypto.lock.
#
#   adhoc-crypto.sh fetch  <name> <file>   downloads <base>/<name> into <file>, then checks it; a file that fails is deleted
#   adhoc-crypto.sh verify <name> <file>   checks <file> as it is
#   <name>: a file of the release, such as adhoc-crypto-android-arm64.so or adhoc-crypto-linux-x64.so.
#   ADHOC_CRYPTO_LOCK=<path> reads another list in place of host/adhoc-crypto.lock.
set -eu

[ $# -eq 3 ] || { sed -n '2,7p' "$0" | sed 's/^# \{0,1\}//'; exit 2; }
action="$1"
name="$2"
file="$3"
here=$(cd "$(dirname "$0")" && pwd)
lock="${ADHOC_CRYPTO_LOCK:-$here/../host/adhoc-crypto.lock}"

fail() {
    if [ "${GITHUB_ACTIONS:-}" = true ]; then echo "::error::$*"; else echo "error: $*" >&2; fi
    exit 1
}

sum() {
    if command -v sha256sum >/dev/null 2>&1; then sha256sum "$1" | cut -d' ' -f1; else shasum -a 256 "$1" | cut -d' ' -f1; fi
}

case "$action" in fetch|verify) ;; *) fail "the action is fetch or verify, not $action" ;; esac
[ -f "$lock" ] || fail "the list of trusted files of the library of encryption is not here: $lock"
want=$(awk -v n="$name" 'NF == 2 && $2 == n && length($1) == 64 { print $1 }' "$lock")
[ -n "$want" ] || fail "$name is not in $lock: no hash of it is trusted, so it is not used"

case "$action" in
    fetch)
        base=$(awk '$1 == "base" { print $2 }' "$lock")
        [ -n "$base" ] || fail "$lock has no line: base <address>"
        rm -f "$file"
        curl -fsSL --retry 3 --retry-delay 2 --connect-timeout 20 -o "$file" "$base/$name" || { rm -f "$file"; fail "$name did not come from $base"; }
        ;;
    verify) [ -f "$file" ] || fail "$file is not there" ;;
esac

got=$(sum "$file")
if [ "$got" != "$want" ]; then
    [ "$action" = fetch ] && rm -f "$file"
    fail "$name does not match the SHA-256 that this repository trusts. Trusted: $want. Found: $got. The release of adhoc-crypto was probably built again: if you trust it, update host/adhoc-crypto.lock ( its header tells how )"
fi
echo "$name: SHA-256 ok"
