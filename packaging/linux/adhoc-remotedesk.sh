#!/bin/sh
# Starts AdHoc RemoteDesk from a copy of its own, in the folder of the user. The program keeps its key, its settings and the answer
# of the Wayland portal beside itself, and the folder of the package cannot be written by a user.
set -e
lib=/usr/lib/adhoc-remotedesk
home="${XDG_DATA_HOME:-$HOME/.local/share}/adhoc-remotedesk"
mkdir -p "$home"
for from in "$lib"/*; do
    to="$home/$(basename "$from")"
    cmp -s "$from" "$to" 2>/dev/null || { cp -f "$from" "$to.new" && mv -f "$to.new" "$to"; }
done
exec "$home/adhoc-remotedesk" "$@"
