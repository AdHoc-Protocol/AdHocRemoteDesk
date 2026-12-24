# Third-party notices

AdHoc RemoteDesk contains the software of other authors. This file names each part, its version, its license and where it comes
from. The license texts are in the folder [`third-party`](third-party) and in [`keymap/LICENSE`](keymap/LICENSE). Each archive,
installer and package of a release has this file and these folders: in the folder of the program, or, in the `.deb`, in
`/usr/share/doc/adhoc-remotedesk`.

AdHoc RemoteDesk itself is under the license in the file [`LICENSE`](LICENSE).

Some parts are made by [packaging/notices.mjs](packaging/notices.mjs) from `host/Cargo.lock` and `viewer/package-lock.json`. Do not
edit the tables between the marks `<!-- name:begin -->` and `<!-- name:end -->` by hand: run the script again.

## What is in which file

| File of the release | Third-party parts |
|:--|:--|
| `adhoc-remotedesk-*.zip`, `*-setup.exe`, `*.tar.gz`, `*.deb` | the Rust crates of the system ([Rust crates](#rust-crates)), libadhoc-crypto with BoringSSL and Zstandard ([libadhoc-crypto](#libadhoc-crypto)), the key table of Chromium ([The key table](#the-key-table)) |
| `AdHocRemoteDesk.apk` | the same, built for Android, and the Kotlin library ([Android](#android)) |
| `AdHocRemoteDesk.html` | the npm packages and the font ([The page](#the-page)), the key table of Chromium |

## libadhoc-crypto

The native library of encryption, `libadhoc-crypto-0.1.dll`, `.so` or `.dylib`, comes beside the program. The program loads it
when a connection first needs it.

| | |
|:--|:--|
| Name and version | adhoc-crypto 0.1 |
| License | Apache-2.0: [`third-party/adhoc-crypto/LICENSE`](third-party/adhoc-crypto/LICENSE), with the [`NOTICE`](third-party/adhoc-crypto/NOTICE) of the library |
| Upstream | https://github.com/AdHoc-Protocol/adhoc-crypto, release `native`, built from commit `bd3bbe6117b380c8e9b82dac7d7ed1a983319201` |
| Which files | The build takes a file only when its SHA-256 is in [`host/adhoc-crypto.lock`](host/adhoc-crypto.lock). The tag `native` of the upstream release moves each time the library is built again, so the hash is the version. |

The library contains, linked in, two other works:

- **BoringSSL** (https://boringssl.googlesource.com/boringssl, Google). Apache-2.0: [`third-party/boringssl/LICENSE`](third-party/boringssl/LICENSE).
  The `NOTICE` of adhoc-crypto says that BoringSSL also has parts under the ISC license and under the OpenSSL and SSLeay
  licenses. The texts of those are in the source files of BoringSSL. adhoc-crypto does not fix the version of BoringSSL: the
  copy of the license here is that of the branch `main` on 2026-12-25.
- **Zstandard** (https://github.com/facebook/zstd, Meta Platforms, Inc. and affiliates). It has two licenses to choose from,
  BSD-3-Clause and GPL-2.0. This product uses it under the BSD license: [`third-party/zstd/LICENSE`](third-party/zstd/LICENSE). The
  `NOTICE` of adhoc-crypto does not name Zstandard, but its build script (`scripts/build.sh`) builds Zstandard into the library.

## Rust crates

The program of each computer and the library of the Android app are built from these crates (the versions are fixed by
[`host/Cargo.lock`](host/Cargo.lock)). A build has only the crates of its own system. The crates of the build scripts and of the
tests are not in the files of a release, so they are not in the list. The text of each license, as the crates carry it, is in
[`third-party/rust-crates-licenses.txt`](third-party/rust-crates-licenses.txt).

Parts that need a remark:

- **option-ext** (MPL-2.0) is a part of `dirs`, in the builds for Linux and macOS. The MPL-2.0 applies to its files only. This
  product does not change them, and their source is at https://github.com/soc/option-ext and on crates.io.
- **r-efi** offers LGPL-2.1-or-later as one of three licenses. This product uses it under MIT or Apache-2.0.
- **openh264 and openh264-sys2** (BSD-2-Clause, with the OpenH264 source of Cisco in `openh264-sys2/upstream`) are in the Linux
  build. The program builds OpenH264 from its source. The patent license that Cisco gives is only for the binary files that Cisco
  itself builds and offers. Because the program builds the code, the H.264 patents apply to whoever distributes or uses this
  build, and each such person must take care of them.
- **aws-lc-rs and aws-lc-sys** (the cryptography of the WebRTC way, from str0m) contain code under Apache-2.0, ISC, MIT and
  BSD-3-Clause, and code that comes from OpenSSL and SSLeay. Their license files are in `rust-crates-licenses.txt`.
- **unsafe-libopus** (BSD-3-Clause) is the Opus codec of Xiph.Org, translated to Rust. Its license file is in
  `rust-crates-licenses.txt`.

<!-- rust-crates:begin -->

389 crates, in the groups of their license. A crate with `OR` lets the user choose a license. The choice here is a permissive one (MIT, Apache-2.0, BSD, Zlib, ISC, Unlicense).

### MIT OR Apache-2.0 (190)

| Crate | Version | Upstream |
|:--|:--|:--|
| aead | 0.6.1 | https://github.com/RustCrypto/traits |
| aes | 0.9.4 | https://github.com/RustCrypto/block-ciphers |
| arboard | 3.7.0 | https://github.com/1Password/arboard |
| arc-swap | 1.9.5 | https://github.com/vorner/arc-swap |
| arrayvec | 0.7.9 | https://github.com/bluss/arrayvec |
| as-raw-xcb-connection | 1.0.1 | https://github.com/psychon/as-raw-xcb-connection |
| asn1-rs | 0.7.2 | https://github.com/rusticata/asn1-rs |
| asn1-rs-derive | 0.6.0 | https://github.com/rusticata/asn1-rs |
| asn1-rs-impl | 0.2.0 | https://github.com/rusticata/asn1-rs |
| async-broadcast | 0.7.2 | https://github.com/smol-rs/async-broadcast |
| async-recursion | 1.2.0 | https://github.com/dcchut/async-recursion |
| async-trait | 0.1.92 | https://github.com/dtolnay/async-trait |
| base64 | 0.23.1 | https://github.com/marshallpierce/rust-base64 |
| bitflags | 2.13.2 | https://github.com/bitflags/bitflags |
| block-buffer | 0.12.1 | https://github.com/RustCrypto/utils |
| bumpalo | 3.20.4 | https://github.com/fitzgen/bumpalo |
| cfg-if | 1.0.5 | https://github.com/rust-lang/cfg-if |
| chacha20 | 0.10.2 | https://github.com/RustCrypto/stream-ciphers |
| cipher | 0.5.2 | https://github.com/RustCrypto/traits |
| cpubits | 0.1.1 | https://github.com/RustCrypto/utils |
| cpufeatures | 0.3.1 | https://github.com/RustCrypto/utils |
| crc | 3.4.0 | https://github.com/mrhooray/crc-rs |
| crc-catalog | 2.5.0 | https://github.com/akhilles/crc-catalog |
| crc32fast | 1.5.6 | https://github.com/srijs/rust-crc32fast |
| crossbeam-utils | 0.8.23 | https://github.com/crossbeam-rs/crossbeam |
| crypto-common | 0.2.2 | https://github.com/RustCrypto/traits |
| ctr | 0.10.1 | https://github.com/RustCrypto/block-modes |
| ctrlc | 3.5.3 | https://github.com/Detegr/rust-ctrlc |
| der-parser | 10.0.0 | https://github.com/rusticata/der-parser |
| deranged | 0.5.9 | https://github.com/jhpratt/deranged |
| digest | 0.11.3 | https://github.com/RustCrypto/traits |
| dimpl | 0.9.0 | https://github.com/algesten/dimpl |
| dirs | 7.0.0 | https://codeberg.org/dirs/dirs-rs |
| dirs-sys | 0.5.0 | https://github.com/dirs-dev/dirs-sys-rs |
| displaydoc | 0.2.7 | https://github.com/yaahc/displaydoc |
| document-features | 0.2.12 | https://github.com/slint-ui/document-features |
| downcast-rs | 1.2.1 | https://github.com/marcianx/downcast-rs |
| enumflags2 | 0.7.12 | https://github.com/meithecatte/enumflags2 |
| enumflags2_derive | 0.7.12 | https://github.com/meithecatte/enumflags2 |
| errno | 0.3.15 | https://github.com/lambda-fairy/rust-errno |
| fdeflate | 0.3.7 | https://github.com/image-rs/fdeflate |
| fixedbitset | 0.5.9 | https://github.com/petgraph/fixedbitset |
| flate2 | 1.1.11 | https://github.com/rust-lang/flate2-rs |
| form_urlencoded | 1.2.3 | https://github.com/servo/rust-url |
| futures-channel | 0.3.34 | https://github.com/rust-lang/futures-rs |
| futures-core | 0.3.34 | https://github.com/rust-lang/futures-rs |
| futures-io | 0.3.34 | https://github.com/rust-lang/futures-rs |
| futures-macro | 0.3.34 | https://github.com/rust-lang/futures-rs |
| futures-task | 0.3.34 | https://github.com/rust-lang/futures-rs |
| futures-util | 0.3.34 | https://github.com/rust-lang/futures-rs |
| getrandom | 0.3.4 | https://github.com/rust-random/getrandom |
| getrandom | 0.4.3 | https://github.com/rust-random/getrandom |
| half | 2.7.1 | https://github.com/VoidStarKat/half-rs |
| hashbrown | 0.15.5 | https://github.com/rust-lang/hashbrown |
| hashbrown | 0.17.2 | https://github.com/rust-lang/hashbrown |
| hermit-abi | 0.5.3 | https://github.com/hermit-os/hermit-rs |
| hex | 0.4.3 | https://github.com/KokaKiwi/rust-hex |
| hmac | 0.13.0 | https://github.com/RustCrypto/MACs |
| hybrid-array | 0.4.15 | https://github.com/RustCrypto/hybrid-array |
| idna | 1.1.0 | https://github.com/servo/rust-url/ |
| image | 0.25.10 | https://github.com/image-rs/image |
| inout | 0.2.6 | https://github.com/RustCrypto/utils |
| ipconfig | 0.3.4 | https://github.com/liranringel/ipconfig |
| ipnet | 2.12.3 | https://github.com/krisprice/ipnet |
| is | 0.12.1 | https://github.com/algesten/str0m |
| jni-sys | 0.4.1 | https://github.com/jni-rs/jni-sys |
| jni-sys-macros | 0.4.1 | https://github.com/jni-rs/jni-sys |
| js-sys | 0.3.107 | https://github.com/wasm-bindgen/wasm-bindgen/tree/master/crates/js-sys |
| lazy_static | 1.5.1 | https://github.com/rust-lang-nursery/lazy-static.rs |
| libc | 0.2.191 | https://github.com/rust-lang/libc |
| libpulse-binding | 2.30.1 | https://github.com/jnqnfe/pulse-binding-rust |
| libpulse-simple-binding | 2.29.0 | https://github.com/jnqnfe/pulse-binding-rust |
| libpulse-simple-sys | 1.22.0 | https://github.com/jnqnfe/pulse-binding-rust |
| libpulse-sys | 1.23.0 | https://github.com/jnqnfe/pulse-binding-rust |
| litrs | 1.1.0 | https://github.com/LukasKalbertodt/litrs |
| lock_api | 0.4.14 | https://github.com/Amanieu/parking_lot |
| lock_api | 0.5.0 | https://github.com/Amanieu/parking_lot |
| log | 0.4.35 | https://github.com/rust-lang/log |
| minimal-lexical | 0.2.1 | https://github.com/Alexhuszagh/minimal-lexical |
| num-bigint | 0.4.8 | https://github.com/rust-num/num-bigint |
| num-complex | 0.4.6 | https://github.com/rust-num/num-complex |
| num-conv | 0.2.2 | https://github.com/jhpratt/num-conv |
| num-derive | 0.4.2 | https://github.com/rust-num/num-derive |
| num-integer | 0.1.47 | https://github.com/rust-num/num-integer |
| num-traits | 0.2.19 | https://github.com/rust-num/num-traits |
| oid-registry | 0.8.1 | https://github.com/rusticata/oid-registry |
| once_cell | 1.21.4 | https://github.com/matklad/once_cell |
| ordered-stream | 0.2.0 | https://github.com/danieldg/ordered-stream |
| parking_lot | 0.12.5 | https://github.com/Amanieu/parking_lot |
| parking_lot | 0.13.0 | https://github.com/Amanieu/parking_lot |
| parking_lot_core | 0.10.0 | https://github.com/Amanieu/parking_lot |
| parking_lot_core | 0.9.12 | https://github.com/Amanieu/parking_lot |
| percent-encoding | 2.3.2 | https://github.com/servo/rust-url/ |
| petgraph | 0.8.3 | https://github.com/petgraph/petgraph |
| piper | 0.2.5 | https://github.com/smol-rs/piper |
| png | 0.18.1 | https://github.com/image-rs/image-png |
| pollster | 1.0.3 | https://github.com/zesterer/pollster |
| powerfmt | 0.2.1 | https://github.com/jhpratt/powerfmt |
| ppv-lite86 | 0.2.21 | https://github.com/cryptocorrosion/cryptocorrosion |
| proc-macro-crate | 3.5.0 | https://github.com/bkchr/proc-macro-crate |
| proc-macro2 | 1.0.107 | https://github.com/dtolnay/proc-macro2 |
| qrcode | 0.15.0 | https://github.com/kennytm/qrcode-rust |
| quick-error | 2.0.1 | http://github.com/tailhook/quick-error |
| quote | 1.0.47 | https://github.com/dtolnay/quote |
| rand | 0.10.4 | https://github.com/rust-random/rand |
| rand | 0.9.5 | https://github.com/rust-random/rand |
| rand_chacha | 0.9.0 | https://github.com/rust-random/rand |
| rand_core | 0.10.1 | https://github.com/rust-random/rand_core |
| rand_core | 0.9.5 | https://github.com/rust-random/rand |
| rcgen | 0.14.10 | https://github.com/rustls/rcgen |
| rusticata-macros | 4.1.0 | https://github.com/rusticata/rusticata-macros |
| rustls-pki-types | 1.16.0 | https://github.com/rustls/pki-types |
| rustversion | 1.0.23 | https://github.com/dtolnay/rustversion |
| scoped-tls | 1.0.1 | https://github.com/alexcrichton/scoped-tls |
| scopeguard | 1.2.0 | https://github.com/bluss/scopeguard |
| sctp-proto | 0.10.9 | https://github.com/algesten/sctp-proto |
| serde | 1.0.229 | https://github.com/serde-rs/serde |
| serde_core | 1.0.229 | https://github.com/serde-rs/serde |
| serde_derive | 1.0.229 | https://github.com/serde-rs/serde |
| serde_repr | 0.1.21 | https://github.com/dtolnay/serde-repr |
| sha2 | 0.11.3 | https://github.com/RustCrypto/hashes |
| signal-hook-mio | 0.2.5 | https://github.com/vorner/signal-hook |
| signal-hook-registry | 1.4.8 | https://github.com/vorner/signal-hook |
| smallvec | 1.16.6 | https://github.com/smallvec/smallvec |
| socket2 | 0.6.5 | https://github.com/rust-lang/socket2 |
| stable_deref_trait | 1.2.1 | https://github.com/storyyeller/stable_deref_trait |
| str0m | 0.26.0 | https://github.com/algesten/str0m |
| str0m-aws-lc-rs | 0.7.0 | https://github.com/algesten/str0m |
| str0m-proto | 0.8.0 | https://github.com/algesten/str0m |
| syn | 2.0.119 | https://github.com/dtolnay/syn |
| syn | 3.0.10 | https://github.com/dtolnay/syn |
| tempfile | 3.27.0 | https://github.com/Stebalien/tempfile |
| thiserror | 2.0.21 | https://github.com/dtolnay/thiserror |
| thiserror-impl | 2.0.21 | https://github.com/dtolnay/thiserror |
| time | 0.3.55 | https://github.com/time-rs/time |
| time-core | 0.1.9 | https://github.com/time-rs/time |
| time-macros | 0.2.32 | https://github.com/time-rs/time |
| toml_datetime | 1.1.3+spec-1.1.0 | https://github.com/toml-rs/toml |
| toml_edit | 0.25.21+spec-1.1.0 | https://github.com/toml-rs/toml |
| toml_parser | 1.1.7+spec-1.1.0 | https://github.com/toml-rs/toml |
| typenum | 1.20.1 | https://github.com/paholg/typenum |
| unicode-segmentation | 1.13.3 | https://github.com/unicode-rs/unicode-segmentation |
| url | 2.5.9 | https://github.com/servo/rust-url |
| wasm-bindgen | 0.2.130 | https://github.com/wasm-bindgen/wasm-bindgen |
| wasm-bindgen-futures | 0.4.80 | https://github.com/wasm-bindgen/wasm-bindgen/tree/master/crates/futures |
| wasm-bindgen-macro | 0.2.130 | https://github.com/wasm-bindgen/wasm-bindgen/tree/master/crates/macro |
| wasm-bindgen-macro-support | 0.2.130 | https://github.com/wasm-bindgen/wasm-bindgen/tree/main/crates/macro-support |
| wasm-bindgen-shared | 0.2.130 | https://github.com/wasm-bindgen/wasm-bindgen/tree/master/crates/shared |
| web-sys | 0.3.107 | https://github.com/wasm-bindgen/wasm-bindgen/tree/master/crates/web-sys |
| weezl | 0.1.12 | https://github.com/image-rs/weezl |
| widestring | 1.2.1 | https://github.com/VoidStarKat/widestring-rs |
| winapi | 0.3.9 | https://github.com/retep998/winapi-rs |
| winapi-i686-pc-windows-gnu | 0.4.0 | https://github.com/retep998/winapi-rs |
| winapi-x86_64-pc-windows-gnu | 0.4.0 | https://github.com/retep998/winapi-rs |
| windows | 0.101.0 | https://github.com/microsoft/windows-rs |
| windows_aarch64_gnullvm | 0.53.1 | https://github.com/microsoft/windows-rs |
| windows_aarch64_msvc | 0.53.1 | https://github.com/microsoft/windows-rs |
| windows_i686_gnu | 0.53.1 | https://github.com/microsoft/windows-rs |
| windows_i686_gnullvm | 0.53.1 | https://github.com/microsoft/windows-rs |
| windows_i686_msvc | 0.53.1 | https://github.com/microsoft/windows-rs |
| windows_x86_64_gnu | 0.53.1 | https://github.com/microsoft/windows-rs |
| windows_x86_64_gnullvm | 0.53.1 | https://github.com/microsoft/windows-rs |
| windows_x86_64_msvc | 0.53.1 | https://github.com/microsoft/windows-rs |
| windows-collections | 0.101.0 | https://github.com/microsoft/windows-rs |
| windows-core | 0.101.0 | https://github.com/microsoft/windows-rs |
| windows-future | 0.101.0 | https://github.com/microsoft/windows-rs |
| windows-implement | 0.101.0 | https://github.com/microsoft/windows-rs |
| windows-interface | 0.101.0 | https://github.com/microsoft/windows-rs |
| windows-link | 0.101.0 | https://github.com/microsoft/windows-rs |
| windows-link | 0.2.1 | https://github.com/microsoft/windows-rs |
| windows-numerics | 0.101.0 | https://github.com/microsoft/windows-rs |
| windows-reference | 0.101.0 | https://github.com/microsoft/windows-rs |
| windows-registry | 0.6.1 | https://github.com/microsoft/windows-rs |
| windows-result | 0.101.0 | https://github.com/microsoft/windows-rs |
| windows-result | 0.4.1 | https://github.com/microsoft/windows-rs |
| windows-strings | 0.101.0 | https://github.com/microsoft/windows-rs |
| windows-strings | 0.5.1 | https://github.com/microsoft/windows-rs |
| windows-sys | 0.101.0 | https://github.com/microsoft/windows-rs |
| windows-sys | 0.60.2 | https://github.com/microsoft/windows-rs |
| windows-sys | 0.61.2 | https://github.com/microsoft/windows-rs |
| windows-targets | 0.53.5 | https://github.com/microsoft/windows-rs |
| windows-threading | 0.101.0 | https://github.com/microsoft/windows-rs |
| windows-time | 0.101.0 | https://github.com/microsoft/windows-rs |
| wl-clipboard-rs | 0.9.5 | https://github.com/YaLTeR/wl-clipboard-rs |
| x11rb | 0.13.2 | https://github.com/psychon/x11rb |
| x11rb | 0.14.0 | https://github.com/psychon/x11rb |
| x11rb-protocol | 0.13.2 | https://github.com/psychon/x11rb |
| x11rb-protocol | 0.14.0 | https://github.com/psychon/x11rb |
| x509-parser | 0.18.1 | https://github.com/rusticata/x509-parser |
| yasna | 0.6.0 | https://github.com/qnighy/yasna.rs |

### MIT (73)

| Crate | Version | Upstream |
|:--|:--|:--|
| ashpd | 0.11.1 | https://github.com/bilelmoussaoui/ashpd |
| ashpd | 0.14.3 | https://github.com/bilelmoussaoui/ashpd |
| block2 | 0.6.2 | https://github.com/madsmtm/objc2 |
| bytes | 1.12.2 | https://github.com/tokio-rs/bytes |
| combine | 4.6.9 | https://github.com/Marwes/combine |
| convert_case | 0.10.0 | https://github.com/rutrum/convert-case |
| cookie-factory | 0.3.3 | https://github.com/rust-bakery/cookie-factory |
| crossterm | 0.29.0 | https://github.com/crossterm-rs/crossterm |
| crossterm_winapi | 0.9.1 | https://github.com/crossterm-rs/crossterm-winapi |
| crunchy | 0.2.4 | https://github.com/eira-fransham/crunchy |
| data-encoding | 2.11.1 | https://github.com/ia0/data-encoding |
| derive_more | 2.1.1 | https://github.com/JelteF/derive_more |
| derive_more-impl | 2.1.1 | https://github.com/JelteF/derive_more |
| dlib | 0.5.3 | https://github.com/elinorbgr/dlib |
| dlopen2 | 0.8.2 | https://github.com/OpenByteDev/dlopen2 |
| endi | 1.1.1 | https://github.com/zeenix/endi |
| fax | 0.2.7 | https://github.com/pdf-rs/fax |
| libredox | 0.1.25 | https://gitlab.redox-os.org/redox-os/libredox |
| libspa | 0.10.1 | https://gitlab.freedesktop.org/pipewire/pipewire-rs |
| libspa-sys | 0.10.1 | https://gitlab.freedesktop.org/pipewire/pipewire-rs |
| mac-addr | 0.3.0 | https://github.com/shellrow/mac-addr |
| memoffset | 0.9.1 | https://github.com/Gilnaa/memoffset |
| mio | 1.2.5 | https://github.com/tokio-rs/mio |
| netdev | 0.48.1 | https://github.com/shellrow/netdev |
| netlink-packet-core | 0.9.0 | https://github.com/rust-netlink/netlink-packet-core |
| netlink-packet-route | 0.33.0 | https://github.com/rust-netlink/netlink-packet-route |
| netlink-sys | 0.9.0 | https://github.com/rust-netlink/netlink-sys |
| nix | 0.32.0 | https://github.com/nix-rust/nix |
| nom | 7.1.3 | https://github.com/Geal/nom |
| nom | 8.0.0 | https://github.com/rust-bakery/nom |
| objc2 | 0.6.5 | https://github.com/madsmtm/objc2 |
| objc2-encode | 4.1.0 | https://github.com/madsmtm/objc2 |
| objc2-foundation | 0.3.2 | https://github.com/madsmtm/objc2 |
| os_pipe | 1.2.3 | https://github.com/oconnor663/os_pipe.rs |
| pipewire | 0.10.1 | https://gitlab.freedesktop.org/pipewire/pipewire-rs |
| pipewire-sys | 0.10.1 | https://gitlab.freedesktop.org/pipewire/pipewire-rs |
| plist | 1.10.5 | https://github.com/ebarnard/rust-plist/ |
| quick-xml | 0.41.0 | https://github.com/tafia/quick-xml |
| quick-xml | 0.42.0 | https://github.com/tafia/quick-xml |
| redox_syscall | 0.5.18 | https://gitlab.redox-os.org/redox-os/syscall |
| redox_syscall | 0.9.5 | https://gitlab.redox-os.org/redox-os/kernel |
| redox_users | 0.5.3 | https://gitlab.redox-os.org/redox-os/users |
| rfd | 0.16.1 | https://github.com/PolyMeilex/rfd |
| simd-adler32 | 0.3.10 | https://github.com/mcountryman/simd-adler32 |
| slab | 0.4.12 | https://github.com/tokio-rs/slab |
| synstructure | 0.13.2 | https://github.com/mystor/synstructure |
| synstructure | 0.14.0 | https://github.com/mystor/synstructure |
| tiff | 0.11.3 | https://github.com/image-rs/image-tiff |
| tokio | 1.54.1 | https://github.com/tokio-rs/tokio |
| tracing | 0.1.44 | https://github.com/tokio-rs/tracing |
| tracing-attributes | 0.1.31 | https://github.com/tokio-rs/tracing |
| tracing-core | 0.1.36 | https://github.com/tokio-rs/tracing |
| tree_magic_mini | 3.2.2 | https://github.com/mbrubeck/tree_magic/ |
| uds_windows | 1.2.1 | https://github.com/haraldh/rust_uds_windows |
| urlencoding | 2.1.3 | https://github.com/kornelski/rust_urlencoding |
| wayland-backend | 0.3.17 | https://github.com/smithay/wayland-rs |
| wayland-client | 0.31.15 | https://github.com/smithay/wayland-rs |
| wayland-protocols | 0.32.13 | https://github.com/smithay/wayland-rs |
| wayland-protocols-wlr | 0.3.12 | https://github.com/smithay/wayland-rs |
| wayland-scanner | 0.31.11 | https://github.com/smithay/wayland-rs |
| wayland-sys | 0.31.11 | https://github.com/smithay/wayland-rs |
| winnow | 1.0.5 | https://github.com/winnow-rs/winnow |
| zbus | 5.19.0 | https://github.com/z-galaxy/zbus/ |
| zbus | 6.6.0 | https://github.com/z-galaxy/zbus/ |
| zbus_macros | 5.19.0 | https://github.com/z-galaxy/zbus/ |
| zbus_macros | 6.6.0 | https://github.com/z-galaxy/zbus/ |
| zbus_names | 4.3.5 | https://github.com/z-galaxy/zbus/ |
| zbus_utils | 6.2.0 | https://github.com/z-galaxy/zbus/ |
| zcheapstr | 1.4.0 | https://github.com/z-galaxy/zcheapstr/ |
| zruntime | 0.2.4 | https://github.com/z-galaxy/zruntime |
| zvariant | 5.15.1 | https://github.com/z-galaxy/zbus/ |
| zvariant_derive | 5.15.1 | https://github.com/z-galaxy/zbus/ |
| zvariant_utils | 4.2.0 | https://github.com/z-galaxy/zbus/ |

### Apache-2.0 OR MIT (44)

| Crate | Version | Upstream |
|:--|:--|:--|
| async-channel | 2.5.0 | https://github.com/smol-rs/async-channel |
| async-executor | 1.14.1 | https://github.com/smol-rs/async-executor |
| async-fs | 2.2.0 | https://github.com/smol-rs/async-fs |
| async-io | 2.6.0 | https://github.com/smol-rs/async-io |
| async-lock | 3.5.0 | https://github.com/smol-rs/async-lock |
| async-net | 2.0.0 | https://github.com/smol-rs/async-net |
| async-process | 2.5.0 | https://github.com/smol-rs/async-process |
| async-signal | 0.2.14 | https://github.com/smol-rs/async-signal |
| async-task | 4.7.1 | https://github.com/smol-rs/async-task |
| atomic-waker | 1.1.2 | https://github.com/smol-rs/atomic-waker |
| base16ct | 1.0.0 | https://github.com/RustCrypto/formats |
| base64ct | 1.8.3 | https://github.com/RustCrypto/formats |
| bit-vec | 0.9.1 | https://github.com/contain-rs/bit-vec |
| blocking | 1.7.0 | https://github.com/smol-rs/blocking |
| ccm | 0.6.1 | https://github.com/RustCrypto/AEADs |
| cmov | 0.5.4 | https://github.com/RustCrypto/utils |
| concurrent-queue | 2.5.0 | https://github.com/smol-rs/concurrent-queue |
| const-oid | 0.10.3 | https://github.com/RustCrypto/formats |
| ctutils | 0.4.8 | https://github.com/RustCrypto/utils |
| der | 0.8.3 | https://github.com/RustCrypto/formats |
| der_derive | 0.8.0 | https://github.com/RustCrypto/formats |
| equivalent | 1.0.3 | https://github.com/indexmap-rs/equivalent |
| event-listener | 5.4.2 | https://github.com/smol-rs/event-listener |
| event-listener-strategy | 0.5.4 | https://github.com/smol-rs/event-listener-strategy |
| fastrand | 2.5.0 | https://github.com/smol-rs/fastrand |
| futures-lite | 2.7.0 | https://github.com/smol-rs/futures-lite |
| idna_adapter | 1.2.2 | https://github.com/hsivonen/idna_adapter |
| indexmap | 2.14.2 | https://github.com/indexmap-rs/indexmap |
| parking | 2.2.1 | https://github.com/smol-rs/parking |
| pem-rfc7468 | 1.0.0 | https://github.com/RustCrypto/formats |
| pin-project-lite | 0.2.19 | https://github.com/taiki-e/pin-project-lite |
| pkcs8 | 0.11.0 | https://github.com/RustCrypto/formats |
| polling | 3.11.0 | https://github.com/smol-rs/polling |
| pollster | 0.4.0 | https://github.com/zesterer/pollster |
| rustc-hash | 2.1.3 | https://github.com/rust-lang/rustc-hash |
| sec1 | 0.8.1 | https://github.com/RustCrypto/formats |
| signal-hook | 0.3.18 | https://github.com/vorner/signal-hook |
| signature | 3.0.0 | https://github.com/RustCrypto/traits |
| spki | 0.8.1 | https://github.com/RustCrypto/formats |
| utf_types | 1.0.0 | https://github.com/hsivonen/utf_types |
| utf8_iter | 1.1.0 | https://github.com/hsivonen/utf8_iter |
| uuid | 1.29.3 | https://github.com/uuid-rs/uuid |
| x509-cert | 0.3.1 | https://github.com/RustCrypto/formats |
| zeroize | 1.9.2 | https://github.com/RustCrypto/utils |

### Zlib OR Apache-2.0 OR MIT (25)

| Crate | Version | Upstream |
|:--|:--|:--|
| bytemuck | 1.25.2 | https://github.com/Lokathor/bytemuck |
| dispatch2 | 0.3.1 | https://github.com/madsmtm/objc2 |
| objc2-app-kit | 0.3.2 | https://github.com/madsmtm/objc2 |
| objc2-audio-toolbox | 0.3.2 | https://github.com/madsmtm/objc2 |
| objc2-av-foundation | 0.3.2 | https://github.com/madsmtm/objc2 |
| objc2-avf-audio | 0.3.2 | https://github.com/madsmtm/objc2 |
| objc2-cloud-kit | 0.3.2 | https://github.com/madsmtm/objc2 |
| objc2-core-audio | 0.3.2 | https://github.com/madsmtm/objc2 |
| objc2-core-audio-types | 0.3.2 | https://github.com/madsmtm/objc2 |
| objc2-core-data | 0.3.2 | https://github.com/madsmtm/objc2 |
| objc2-core-foundation | 0.3.2 | https://github.com/madsmtm/objc2 |
| objc2-core-graphics | 0.3.2 | https://github.com/madsmtm/objc2 |
| objc2-core-image | 0.3.2 | https://github.com/madsmtm/objc2 |
| objc2-core-media | 0.3.2 | https://github.com/madsmtm/objc2 |
| objc2-core-text | 0.3.2 | https://github.com/madsmtm/objc2 |
| objc2-core-video | 0.3.2 | https://github.com/madsmtm/objc2 |
| objc2-io-surface | 0.3.2 | https://github.com/madsmtm/objc2 |
| objc2-metal | 0.3.2 | https://github.com/madsmtm/objc2 |
| objc2-quartz-core | 0.3.2 | https://github.com/madsmtm/objc2 |
| objc2-screen-capture-kit | 0.3.2 | https://github.com/madsmtm/objc2 |
| objc2-system-configuration | 0.3.2 | https://github.com/madsmtm/objc2 |
| objc2-uniform-type-identifiers | 0.3.2 | https://github.com/madsmtm/objc2 |
| objc2-video-toolbox | 0.3.2 | https://github.com/madsmtm/objc2 |
| safe_arch | 1.2.0 | https://github.com/Lokathor/safe_arch |
| wide | 1.7.1 | https://github.com/Lokathor/wide |

### Unicode-3.0 (18)

| Crate | Version | Upstream |
|:--|:--|:--|
| icu_collections | 2.4.0 | https://github.com/unicode-org/icu4x |
| icu_locale_core | 2.4.0 | https://github.com/unicode-org/icu4x |
| icu_normalizer | 2.4.0 | https://github.com/unicode-org/icu4x |
| icu_normalizer_data | 2.4.0 | https://github.com/unicode-org/icu4x |
| icu_properties | 2.4.0 | https://github.com/unicode-org/icu4x |
| icu_properties_data | 2.4.0 | https://github.com/unicode-org/icu4x |
| icu_provider | 2.4.0 | https://github.com/unicode-org/icu4x |
| litemap | 0.8.3 | https://github.com/unicode-org/icu4x |
| potential_utf | 0.1.6 | https://github.com/unicode-org/icu4x |
| tinystr | 0.8.5 | https://github.com/unicode-org/icu4x |
| writeable | 0.6.4 | https://github.com/unicode-org/icu4x |
| yoke | 0.8.4 | https://github.com/unicode-org/icu4x |
| yoke-derive | 0.8.4 | https://github.com/unicode-org/icu4x |
| zerofrom | 0.1.8 | https://github.com/unicode-org/icu4x |
| zerofrom-derive | 0.1.8 | https://github.com/unicode-org/icu4x |
| zerotrie | 0.2.5 | https://github.com/unicode-org/icu4x |
| zerovec | 0.11.9 | https://github.com/unicode-org/icu4x |
| zerovec-derive | 0.11.7 | https://github.com/unicode-org/icu4x |

### Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT (5)

| Crate | Version | Upstream |
|:--|:--|:--|
| linux-raw-sys | 0.12.1 | https://github.com/sunfishcode/linux-raw-sys |
| rustix | 1.1.6 | https://github.com/bytecodealliance/rustix |
| wasi | 0.11.1+wasi-snapshot-preview1 | https://github.com/bytecodealliance/wasi |
| wasip2 | 1.0.4+wasi-0.2.12 | https://github.com/bytecodealliance/wasi-rs |
| wit-bindgen | 0.57.1 | https://github.com/bytecodealliance/wit-bindgen |

### MIT OR Apache-2.0 OR Zlib (4)

| Crate | Version | Upstream |
|:--|:--|:--|
| raw-window-handle | 0.6.2 | https://github.com/rust-windowing/raw-window-handle |
| xkeysym | 0.2.1 | https://github.com/notgull/xkeysym |
| zune-core | 0.5.4 | https://github.com/etemesi254/zune-image |
| zune-jpeg | 0.5.15 | https://github.com/etemesi254/zune-image/tree/dev/crates/zune-jpeg |

### BSD-2-Clause (3)

| Crate | Version | Upstream |
|:--|:--|:--|
| arrayref | 0.3.9 | https://github.com/droundy/arrayref |
| openh264 | 0.9.10 | https://github.com/ralfbiedert/openh264-rs |
| openh264-sys2 | 0.9.10 | https://github.com/ralfbiedert/openh264-rs |

### ISC (3)

| Crate | Version | Upstream |
|:--|:--|:--|
| libloading | 0.8.9 | https://github.com/nagisa/rust_libloading/ |
| libloading | 0.9.1 | https://github.com/nagisa/rust_libloading/ |
| untrusted | 0.7.1 | https://github.com/briansmith/untrusted |

### Zlib (3)

| Crate | Version | Upstream |
|:--|:--|:--|
| foldhash | 0.1.5 | https://github.com/orlp/foldhash |
| foldhash | 0.2.0 | https://github.com/orlp/foldhash |
| zlib-rs | 0.6.9 | https://github.com/trifectatechfoundation/zlib-rs |

### Apache-2.0 (2)

| Crate | Version | Upstream |
|:--|:--|:--|
| flagset | 0.4.7 | https://github.com/enarx/flagset |
| gethostname | 1.1.0 | https://codeberg.org/swsnr/gethostname.rs |

### BSD-2-Clause OR Apache-2.0 OR MIT (2)

| Crate | Version | Upstream |
|:--|:--|:--|
| zerocopy | 0.8.66 | https://github.com/google/zerocopy |
| zerocopy-derive | 0.8.66 | https://github.com/google/zerocopy |

### BSD-3-Clause (2)

| Crate | Version | Upstream |
|:--|:--|:--|
| subtle | 2.6.1 | https://github.com/dalek-cryptography/subtle |
| unsafe-libopus | 0.2.0 | https://github.com/DCNick3/unsafe-libopus |

### BSD-3-Clause OR Apache-2.0 (2)

| Crate | Version | Upstream |
|:--|:--|:--|
| moxcms | 0.8.1 | https://github.com/awxkee/moxcms |
| pxfm | 0.1.30 | https://github.com/awxkee/pxfm |

### BSL-1.0 (2)

| Crate | Version | Upstream |
|:--|:--|:--|
| clipboard-win | 5.4.3 | https://github.com/DoumanAsh/clipboard-win |
| error-code | 3.4.0 | https://github.com/DoumanAsh/error-code |

### MIT OR Apache-2.0 OR LGPL-2.1-or-later (2)

| Crate | Version | Upstream |
|:--|:--|:--|
| r-efi | 5.3.0 | https://github.com/r-efi/r-efi |
| r-efi | 6.0.0 | https://github.com/r-efi/r-efi |

### MIT OR Zlib OR Apache-2.0 (2)

| Crate | Version | Upstream |
|:--|:--|:--|
| miniz_oxide | 0.8.9 | https://github.com/Frommi/miniz_oxide/tree/master/miniz_oxide |
| miniz_oxide | 0.9.1 | https://github.com/Frommi/miniz_oxide/tree/master/miniz_oxide |

### Unlicense OR MIT (2)

| Crate | Version | Upstream |
|:--|:--|:--|
| byteorder-lite | 0.1.0 | https://github.com/image-rs/byteorder-lite |
| memchr | 2.8.3 | https://github.com/BurntSushi/memchr |

### (MIT OR Apache-2.0) AND Unicode-3.0 (1)

| Crate | Version | Upstream |
|:--|:--|:--|
| unicode-ident | 1.0.27 | https://github.com/dtolnay/unicode-ident |

### 0BSD OR MIT OR Apache-2.0 (1)

| Crate | Version | Upstream |
|:--|:--|:--|
| adler2 | 2.0.1 | https://github.com/oyvindln/adler2 |

### ISC AND (Apache-2.0 OR ISC) (1)

| Crate | Version | Upstream |
|:--|:--|:--|
| aws-lc-rs | 1.19.0 | https://github.com/aws/aws-lc-rs |

### ISC AND (Apache-2.0 OR ISC) AND Apache-2.0 AND MIT AND BSD-3-Clause AND (Apache-2.0 OR ISC OR MIT) AND (Apache-2.0 OR ISC OR MIT-0) (1)

| Crate | Version | Upstream |
|:--|:--|:--|
| aws-lc-sys | 0.47.0 | https://github.com/aws/aws-lc-rs |

### MPL-2.0 (1)

| Crate | Version | Upstream |
|:--|:--|:--|
| option-ext | 0.2.0 | https://github.com/soc/option-ext |

### Crates that carry no license file (40)

The package of each of these has no license file. Each is under the license of its manifest, which is named in the group above; the text and the copyright notice are in its upstream repository.

| Crate | Version | License | Upstream |
|:--|:--|:--|:--|
| asn1-rs-impl | 0.2.0 | MIT OR Apache-2.0 | https://github.com/rusticata/asn1-rs |
| block2 | 0.6.2 | MIT | https://github.com/madsmtm/objc2 |
| clipboard-win | 5.4.3 | BSL-1.0 | https://github.com/DoumanAsh/clipboard-win |
| cookie-factory | 0.3.3 | MIT | https://github.com/rust-bakery/cookie-factory |
| crc-catalog | 2.5.0 | MIT OR Apache-2.0 | https://github.com/akhilles/crc-catalog |
| dispatch2 | 0.3.1 | Zlib OR Apache-2.0 OR MIT | https://github.com/madsmtm/objc2 |
| dlopen2 | 0.8.2 | MIT | https://github.com/OpenByteDev/dlopen2 |
| is | 0.12.1 | MIT OR Apache-2.0 | https://github.com/algesten/str0m |
| jni-sys-macros | 0.4.1 | MIT OR Apache-2.0 | https://github.com/jni-rs/jni-sys |
| objc2 | 0.6.5 | MIT | https://github.com/madsmtm/objc2 |
| objc2-app-kit | 0.3.2 | Zlib OR Apache-2.0 OR MIT | https://github.com/madsmtm/objc2 |
| objc2-audio-toolbox | 0.3.2 | Zlib OR Apache-2.0 OR MIT | https://github.com/madsmtm/objc2 |
| objc2-av-foundation | 0.3.2 | Zlib OR Apache-2.0 OR MIT | https://github.com/madsmtm/objc2 |
| objc2-avf-audio | 0.3.2 | Zlib OR Apache-2.0 OR MIT | https://github.com/madsmtm/objc2 |
| objc2-cloud-kit | 0.3.2 | Zlib OR Apache-2.0 OR MIT | https://github.com/madsmtm/objc2 |
| objc2-core-audio | 0.3.2 | Zlib OR Apache-2.0 OR MIT | https://github.com/madsmtm/objc2 |
| objc2-core-audio-types | 0.3.2 | Zlib OR Apache-2.0 OR MIT | https://github.com/madsmtm/objc2 |
| objc2-core-data | 0.3.2 | Zlib OR Apache-2.0 OR MIT | https://github.com/madsmtm/objc2 |
| objc2-core-foundation | 0.3.2 | Zlib OR Apache-2.0 OR MIT | https://github.com/madsmtm/objc2 |
| objc2-core-graphics | 0.3.2 | Zlib OR Apache-2.0 OR MIT | https://github.com/madsmtm/objc2 |
| objc2-core-image | 0.3.2 | Zlib OR Apache-2.0 OR MIT | https://github.com/madsmtm/objc2 |
| objc2-core-media | 0.3.2 | Zlib OR Apache-2.0 OR MIT | https://github.com/madsmtm/objc2 |
| objc2-core-text | 0.3.2 | Zlib OR Apache-2.0 OR MIT | https://github.com/madsmtm/objc2 |
| objc2-core-video | 0.3.2 | Zlib OR Apache-2.0 OR MIT | https://github.com/madsmtm/objc2 |
| objc2-encode | 4.1.0 | MIT | https://github.com/madsmtm/objc2 |
| objc2-foundation | 0.3.2 | MIT | https://github.com/madsmtm/objc2 |
| objc2-io-surface | 0.3.2 | Zlib OR Apache-2.0 OR MIT | https://github.com/madsmtm/objc2 |
| objc2-metal | 0.3.2 | Zlib OR Apache-2.0 OR MIT | https://github.com/madsmtm/objc2 |
| objc2-quartz-core | 0.3.2 | Zlib OR Apache-2.0 OR MIT | https://github.com/madsmtm/objc2 |
| objc2-screen-capture-kit | 0.3.2 | Zlib OR Apache-2.0 OR MIT | https://github.com/madsmtm/objc2 |
| objc2-system-configuration | 0.3.2 | Zlib OR Apache-2.0 OR MIT | https://github.com/madsmtm/objc2 |
| objc2-uniform-type-identifiers | 0.3.2 | Zlib OR Apache-2.0 OR MIT | https://github.com/madsmtm/objc2 |
| objc2-video-toolbox | 0.3.2 | Zlib OR Apache-2.0 OR MIT | https://github.com/madsmtm/objc2 |
| openh264 | 0.9.10 | BSD-2-Clause | https://github.com/ralfbiedert/openh264-rs |
| r-efi | 5.3.0 | MIT OR Apache-2.0 OR LGPL-2.1-or-later | https://github.com/r-efi/r-efi |
| r-efi | 6.0.0 | MIT OR Apache-2.0 OR LGPL-2.1-or-later | https://github.com/r-efi/r-efi |
| str0m-aws-lc-rs | 0.7.0 | MIT OR Apache-2.0 | https://github.com/algesten/str0m |
| str0m-proto | 0.8.0 | MIT OR Apache-2.0 | https://github.com/algesten/str0m |
| winapi-i686-pc-windows-gnu | 0.4.0 | MIT OR Apache-2.0 | https://github.com/retep998/winapi-rs |
| winapi-x86_64-pc-windows-gnu | 0.4.0 | MIT OR Apache-2.0 | https://github.com/retep998/winapi-rs |

<!-- rust-crates:end -->

## The page

`AdHocRemoteDesk.html` (and `viewer.js`) contain these npm packages, bundled by esbuild. The page has the license notice of
`dockview-core` in its code. The bundle has no other packages. Tools that only build the page (esbuild, TypeScript, jsdom) are not
in it.

<!-- npm-packages:begin -->

| Package | Version | License | Upstream |
|:--|:--|:--|:--|
| dockview | 8.11.1 | MIT | https://github.com/dockview/dockview |
| dockview-core | 8.11.1 | MIT | https://github.com/dockview/dockview |
| hachure-fill | 0.5.2 | MIT | https://github.com/pshihn/hachure-fill |
| jsqr | 1.4.0 | Apache-2.0 | https://github.com/cozmo/jsQR |
| path-data-parser | 0.1.0 | MIT | https://github.com/pshihn/path-data-parser |
| points-on-curve | 0.2.0 | MIT | https://github.com/pshihn/bezier-points |
| points-on-path | 0.2.1 | MIT | https://github.com/pshihn/points-on-path |
| roughjs | 4.6.6 | MIT | https://github.com/pshihn/rough |

<!-- npm-packages:end -->

**Font.** The font **Coming Soon** (Copyright (c) 2010 by Open Window, Apache-2.0, https://fonts.google.com/specimen/Coming+Soon,
source https://github.com/google/fonts) is in the page and in the pictures `docs/*.svg` as base64 data (the file
`coming-soon-latin-400-normal.woff2` of the npm package `@fontsource/coming-soon`,
https://github.com/fontsource/font-files). The text of the Apache License 2.0 is in
[`third-party/adhoc-crypto/LICENSE`](third-party/adhoc-crypto/LICENSE), as the same text.

## The key table

`keymap/dom_code_data.inc` is from the Chromium project (Copyright 2013 The Chromium Authors, BSD-3-Clause):
[`keymap/LICENSE`](keymap/LICENSE). `host/src/keymap.rs` and `viewer/src/keymap.ts` are made from it by `keymap/gen.mjs`. In the
files of a release, the license is `third-party/chromium-keymap-LICENSE`.

## Android

The app (`android/`) has no AndroidX. The APK contains:

- the host library `libadhoc_remotedesk.so` ([Rust crates](#rust-crates)) and `libadhoc-crypto-0.1.so` ([libadhoc-crypto](#libadhoc-crypto));
- the **Kotlin Standard Library** and the **JetBrains Annotations** (Apache-2.0, JetBrains s.r.o. and the Kotlin contributors,
  https://github.com/JetBrains/kotlin and https://github.com/JetBrains/java-annotations). The Android Gradle Plugin adds them to the
  app, and R8 removes what the app does not use. Their version is the one that the plugin brings at build time.

## The Windows installer

`adhoc-remotedesk-windows-*-setup.exe` is made by Inno Setup (https://jrsoftware.org/isinfo.php, Copyright Jordan Russell and
Martijn Laan). The installer contains the setup program of Inno Setup. The license of Inno Setup allows the distribution of the installers that it makes.

## Libraries of the system

The program also uses libraries that are on the computer and that it does not contain: PipeWire, PulseAudio, libva, the
libraries of the window systems and the frameworks of macOS and Windows. The `.deb` names the packages in its `Depends` line.

## The AdHoc runtime

`host/protocol` and `viewer/protocol` contain the AdHoc runtime. It has the same author as this product and a license of its own:
[`host/protocol/lib/LICENSE.md`](host/protocol/lib/LICENSE.md) and [`viewer/protocol/lib/LICENSE.md`](viewer/protocol/lib/LICENSE.md).
