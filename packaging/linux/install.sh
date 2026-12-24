#!/bin/sh
# Installs AdHoc RemoteDesk from the folder of the unpacked adhoc-remotedesk-linux-x64.tar.gz, with the unit of systemd for the user.
#
#   ./install.sh                 as a user: the program in ~/.local/share/adhoc-remotedesk, the unit in ~/.config/systemd/user
#   sudo ./install.sh            for all users: /usr/local/lib/adhoc-remotedesk, /usr/local/bin, /usr/local/lib/systemd/user
#   ./install.sh --enable        also: the unit is turned on and started (systemctl --user enable --now); never by default
#   ./install.sh --uninstall     removes what this script put in place; the key and the settings of the program stay
#   ./install.sh --program DIR   the folder with adhoc-remotedesk and libadhoc-crypto-*.so; default: the folder of this script, then .
set -eu

enable=0
remove=0
program=""
while [ $# -gt 0 ]; do
    case "$1" in
        --enable) enable=1 ;;
        --uninstall) remove=1 ;;
        --program) shift; program="$1" ;;
        -h|--help) sed -n '2,9p' "$0" | sed 's/^# \{0,1\}//'; exit 0 ;;
        *) echo "unknown option: $1" >&2; exit 2 ;;
    esac
    shift
done

here=$(cd "$(dirname "$0")" && pwd)
if [ -z "$program" ]; then
    for d in "$here" "$here/.." .; do
        if [ -f "$d/adhoc-remotedesk" ]; then program="$d"; break; fi
    done
fi

if [ "$(id -u)" -eq 0 ]; then
    mode=system
    lib=/usr/local/lib/adhoc-remotedesk
    bin=/usr/local/bin/adhoc-remotedesk
    unit=/usr/local/lib/systemd/user/adhoc-remotedesk.service
else
    mode=user
    data="${XDG_DATA_HOME:-$HOME/.local/share}"
    lib="$data/adhoc-remotedesk"
    bin="$HOME/.local/bin/adhoc-remotedesk"
    unit="${XDG_CONFIG_HOME:-$HOME/.config}/systemd/user/adhoc-remotedesk.service"
fi

if [ "$remove" -eq 1 ]; then
    if [ "$mode" = user ] && command -v systemctl >/dev/null 2>&1; then
        systemctl --user disable --now adhoc-remotedesk 2>/dev/null || true
    fi
    rm -f "$unit" "$bin"
    if [ "$mode" = system ]; then
        rm -f "$lib"/adhoc-remotedesk "$lib"/libadhoc-crypto-*.so
        rmdir "$lib" 2>/dev/null || true
    else
        rm -f "$lib"/adhoc-remotedesk "$lib"/libadhoc-crypto-*.so
        echo "The key and the settings stay in $lib. Delete that folder to remove them."
    fi
    command -v systemctl >/dev/null 2>&1 && systemctl --user daemon-reload 2>/dev/null || true
    echo "Removed."
    exit 0
fi

if [ ! -f "$program/adhoc-remotedesk" ]; then
    echo "adhoc-remotedesk is not in '$program': unpack the tar.gz and run this script from its folder, or give --program DIR" >&2
    exit 1
fi
set -- "$program"/libadhoc-crypto-*.so
if [ ! -f "$1" ]; then
    echo "the library of encryption libadhoc-crypto-*.so is not in '$program': the program connects to nobody without it" >&2
    exit 1
fi

mkdir -p "$lib" "$(dirname "$bin")" "$(dirname "$unit")"
# the program of a running service is replaced by a new file, not written over
for f in "$program/adhoc-remotedesk" "$program"/libadhoc-crypto-*.so; do
    cp -f "$f" "$lib/$(basename "$f").new"
    mv -f "$lib/$(basename "$f").new" "$lib/$(basename "$f")"
done
chmod 755 "$lib/adhoc-remotedesk"

if [ "$mode" = system ]; then
    # the folder of all users is not written by them: each user runs a copy of the program of its own folder ( adhoc-remotedesk.sh )
    sed "s|^lib=.*|lib=$lib|" "$here/adhoc-remotedesk.sh" > "$bin"
    chmod 755 "$bin"
    exec_path="$bin"
else
    # the program is run where it is: its key and its settings are beside it
    ln -sf "$lib/adhoc-remotedesk" "$bin"
    exec_path="$lib/adhoc-remotedesk"
fi
sed "s|^ExecStart=/usr/bin/adhoc-remotedesk|ExecStart=$exec_path|" "$here/adhoc-remotedesk.service" > "$unit"

if command -v systemctl >/dev/null 2>&1; then
    systemctl --user daemon-reload 2>/dev/null || true
fi
echo "Installed: $lib, $bin, $unit"
if [ "$enable" -eq 1 ]; then
    systemctl --user enable --now adhoc-remotedesk
    echo "The service runs. Its line: journalctl --user -u adhoc-remotedesk"
else
    echo "Not turned on. To start it with your graphical session: systemctl --user enable --now adhoc-remotedesk"
fi
