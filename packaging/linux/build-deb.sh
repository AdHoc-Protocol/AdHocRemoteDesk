#!/bin/sh
# Builds adhoc-remotedesk_<version>_<arch>.deb: the program, its encryption library, the launcher and the unit of the user.
#
#   build-deb.sh <program> <library> <version> [out-folder]
#   <program>: the adhoc-remotedesk of Linux; <library>: libadhoc-crypto-0.1.so; <version>: as in host/Cargo.toml.
#   MAINTAINER="Name <mail>" sets the field Maintainer. Needs dpkg-deb; dpkg-shlibdeps makes the field Depends (else a fixed list).
set -eu

[ $# -ge 3 ] || { sed -n '2,6p' "$0" | sed 's/^# \{0,1\}//'; exit 2; }
program=$(cd "$(dirname "$1")" && pwd)/$(basename "$1")
library=$(cd "$(dirname "$2")" && pwd)/$(basename "$2")
version="$3"
out="${4:-.}"
mkdir -p "$out"
out=$(cd "$out" && pwd)
here=$(cd "$(dirname "$0")" && pwd)
arch=$(dpkg --print-architecture)
maintainer="${MAINTAINER:-AdHoc Protocol <noreply@github.com>}"

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
root="$work/root"
install -d "$root/DEBIAN" "$root/usr/bin" "$root/usr/lib/adhoc-remotedesk" "$root/usr/lib/systemd/user" "$root/usr/share/doc/adhoc-remotedesk"
install -m 755 "$program" "$root/usr/lib/adhoc-remotedesk/adhoc-remotedesk"
install -m 644 "$library" "$root/usr/lib/adhoc-remotedesk/$(basename "$library")"
command -v strip >/dev/null 2>&1 && strip --strip-unneeded "$root/usr/lib/adhoc-remotedesk/adhoc-remotedesk" || true
install -m 755 "$here/adhoc-remotedesk.sh" "$root/usr/bin/adhoc-remotedesk"
install -m 644 "$here/adhoc-remotedesk.service" "$root/usr/lib/systemd/user/adhoc-remotedesk.service"
cat > "$root/usr/share/doc/adhoc-remotedesk/copyright" <<COPYRIGHT
Format: https://www.debian.org/doc/packaging-manuals/copyright-format/1.0/
Upstream-Name: AdHoc RemoteDesk
Source: https://github.com/AdHoc-Protocol/AdHocRemoteDesk
Comment: The full text of the license is the file /usr/share/doc/adhoc-remotedesk/LICENSE. The license is not one of the
 licenses of Debian, so it is not in /usr/share/common-licenses; this package carries it. The third-party software in this
 package, and its licenses, are in /usr/share/doc/adhoc-remotedesk/THIRD_PARTY_NOTICES.md and in the folder
 /usr/share/doc/adhoc-remotedesk/third-party.

Files: *
Copyright: 2026 Chikirev Sirguy, Unirail Group
License: PolyForm-Shield-1.0.0

Files: host/protocol/lib/* viewer/protocol/lib/*
Copyright: 2025 Chikirev Sirguy, Unirail Group
License: PolyForm-Shield-1.0.0

Files: host/protocol/gen/* viewer/protocol/gen/*
Copyright: 2025 Chikirev Sirguy, Unirail Group
License: unrestricted
 Code that the AdHoc generator made. You can use, change and give it to others without restriction and without attribution.

License: PolyForm-Shield-1.0.0
 PolyForm Shield License 1.0.0, https://polyformproject.org/licenses/shield/1.0.0
 .
 You can use, change and give this software to others for any purpose, except to provide a product that competes with it.
 This package carries the full text in /usr/share/doc/adhoc-remotedesk/LICENSE.
COPYRIGHT
# the license of the program, and the notices and the licenses of what it contains ( the repository root is two folders above this script )
repo=$(cd "$here/../.." && pwd)
doc="$root/usr/share/doc/adhoc-remotedesk"
install -m 644 "$repo/LICENSE" "$doc/LICENSE"
install -m 644 "$repo/THIRD_PARTY_NOTICES.md" "$doc/THIRD_PARTY_NOTICES.md"
cp -R "$repo/third-party" "$doc/third-party"
install -m 644 "$repo/keymap/LICENSE" "$doc/third-party/chromium-keymap-LICENSE"
find "$doc/third-party" -type d -exec chmod 755 {} + -o -type f -exec chmod 644 {} +

# Depends: the libraries the program links to, found by dpkg-shlibdeps; else a fixed list
depends=""
if command -v dpkg-shlibdeps >/dev/null 2>&1; then
    mkdir -p "$work/debian"
    printf 'Source: adhoc-remotedesk\n\nPackage: adhoc-remotedesk\nArchitecture: any\n' > "$work/debian/control"
    depends=$(cd "$work" && dpkg-shlibdeps -O -e"$root/usr/lib/adhoc-remotedesk/adhoc-remotedesk" 2>/dev/null | sed -n 's/^shlibs:Depends=//p')
fi
[ -n "$depends" ] || depends="libc6, libgcc-s1, libstdc++6, libpipewire-0.3-0t64 | libpipewire-0.3-0, libpulse0, libx11-6, libdbus-1-3"

size=$(du -sk "$root/usr" | cut -f1)
cat > "$root/DEBIAN/control" <<CONTROL
Package: adhoc-remotedesk
Version: $version
Architecture: $arch
Maintainer: $maintainer
Installed-Size: $size
Depends: $depends
Recommends: xdg-desktop-portal
Section: net
Priority: optional
Homepage: https://github.com/AdHoc-Protocol/AdHocRemoteDesk
Description: See and control this computer from a browser
 The program of the remote computer. Another device opens its page in a browser
 and connects with a line that the program shows; everything is encrypted end
 to end. Run it as: adhoc-remotedesk. To start it with the graphical session:
 systemctl --user enable --now adhoc-remotedesk
CONTROL

dpkg-deb --root-owner-group --build "$root" "$out/adhoc-remotedesk_${version}_${arch}.deb"
