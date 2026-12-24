#!/bin/sh
# Installs AdHoc RemoteDesk for the user of a Mac, from the folder of the unpacked adhoc-remotedesk-macos-*.tar.gz.
#
#   ./install.sh                    the program into ~/Library/Application Support/AdHoc RemoteDesk, the agent into ~/Library/LaunchAgents
#   ./install.sh --enable           also: the agent starts now and at each login (launchctl bootstrap); never by default
#   ./install.sh --enable -- OPTIONS   the options of the program for the agent, such as: --relay 'Tr7k>router.example.org:40000>'
#   ./install.sh --uninstall        removes the agent and the program; the key and the settings stay in the folder
#   ./install.sh --program DIR      the folder with adhoc-remotedesk and libadhoc-crypto-*.dylib; default: the folder of this script, then .
#
# The first start asks for two permissions in System Settings > Privacy & Security: Screen Recording and Accessibility, for
# adhoc-remotedesk. Allow both, then run: launchctl kickstart -k gui/$(id -u)/org.adhoc.remotedesk
set -eu

label=org.adhoc.remotedesk
enable=0
remove=0
program=""
while [ $# -gt 0 ]; do
    case "$1" in
        --enable) enable=1 ;;
        --uninstall) remove=1 ;;
        --program) shift; program="$1" ;;
        -h|--help) sed -n '2,10p' "$0" | sed 's/^# \{0,1\}//'; exit 0 ;;
        --) shift; break ;;
        *) echo "unknown option: $1" >&2; exit 2 ;;
    esac
    shift
done

here=$(cd "$(dirname "$0")" && pwd)
folder="$HOME/Library/Application Support/AdHoc RemoteDesk"
agent="$HOME/Library/LaunchAgents/$label.plist"
log="$HOME/Library/Logs/AdHocRemoteDesk.log"
domain="gui/$(id -u)"

if [ "$remove" -eq 1 ]; then
    launchctl bootout "$domain/$label" 2>/dev/null || true
    rm -f "$agent" "$folder/adhoc-remotedesk" "$folder"/libadhoc-crypto-*.dylib
    echo "Removed. The key and the settings stay in: $folder"
    exit 0
fi

if [ -z "$program" ]; then
    for d in "$here" "$here/.." .; do
        if [ -f "$d/adhoc-remotedesk" ]; then program="$d"; break; fi
    done
fi
[ -f "$program/adhoc-remotedesk" ] || { echo "adhoc-remotedesk is not in '$program': run this script from the unpacked folder, or give --program DIR" >&2; exit 1; }
options=""
for o in "$@"; do
    e=$(printf '%s' "$o" | sed -e 's/&/\&amp;/g' -e 's/</\&lt;/g' -e 's/>/\&gt;/g')
    options="$options<string>$e</string>"
done
set -- "$program"/libadhoc-crypto-*.dylib
[ -f "$1" ] || { echo "the library of encryption libadhoc-crypto-*.dylib is not in '$program': the program connects to nobody without it" >&2; exit 1; }

mkdir -p "$folder" "$HOME/Library/LaunchAgents" "$HOME/Library/Logs"
for f in "$program/adhoc-remotedesk" "$program"/libadhoc-crypto-*.dylib; do
    cp -f "$f" "$folder/$(basename "$f").new"
    mv -f "$folder/$(basename "$f").new" "$folder/$(basename "$f")"
done
chmod 755 "$folder/adhoc-remotedesk"
# a file downloaded with a browser is marked, and macOS stops it
xattr -dr com.apple.quarantine "$folder" 2>/dev/null || true

# the plist: its paths filled in; | parts the fields of sed, and a path has none
esc() { printf '%s' "$1" | sed 's/[&|\\]/\\&/g'; }
sed -e "s|__PROGRAM__|$(esc "$folder/adhoc-remotedesk")|" \
    -e "s|__FOLDER__|$(esc "$folder")|" \
    -e "s|__LOG__|$(esc "$log")|g" \
    -e "s|<!-- __OPTIONS__ -->|$(esc "$options")|" \
    "$here/org.adhoc.remotedesk.plist" > "$agent"
plutil -lint "$agent" >/dev/null 2>&1 || { [ "$(uname)" = Darwin ] && { echo "the agent file is not valid: $agent" >&2; exit 1; }; }
echo "Installed: $folder and $agent"

if [ "$enable" -eq 1 ]; then
    launchctl bootout "$domain/$label" 2>/dev/null || true
    launchctl bootstrap "$domain" "$agent"
    echo "The agent runs. Its log: $log (the line to give out is there). Allow Screen Recording and Accessibility when macOS asks."
else
    echo "Not turned on. To start it now and at each login: ./install.sh --enable"
fi
