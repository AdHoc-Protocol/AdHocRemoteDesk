// The machine of AdHoc RemoteDesk: shows its desktop to a viewer page and takes its input.
//
// A library, so that the program of a computer ( src/main.rs ) and the app of a phone ( ../android, which loads it as
// libadhoc_remotedesk.so ) run the same host. protocol/ is the code AdHoc generates from RemoteDesk.cs ( deployed there by
// generated/RemoteDesk.md ): its modules must sit at the root of the crate as `lib` and `gen`.

extern crate alloc; // the runtime of protocol/ is written on `alloc::`

#[allow(dead_code, unused_imports, unused_variables, unused_mut, non_snake_case, non_camel_case_types, non_upper_case_globals, unreachable_code)]
#[path = "../protocol/lib/mod.rs"]
pub mod lib;

#[allow(dead_code, unused_imports, unused_variables, unused_mut, unused_parens, non_snake_case, non_camel_case_types, non_upper_case_globals, unreachable_code)]
#[path = "../protocol/gen/mod.rs"]
pub mod gen;

#[allow(dead_code, unused_imports, unused_variables, unused_mut, non_snake_case, non_camel_case_types, non_upper_case_globals, unreachable_code)]
mod lib_extra; // sockets for the tests

#[macro_use]
mod lang; // before the console: its tr! and tsay! are for the modules after it
#[macro_use]
mod console; // first: its say! is for the modules after it

#[cfg(windows)]
#[path = "win/mod.rs"]
pub mod os;

#[cfg(target_os = "linux")]
#[path = "linux/mod.rs"]
pub mod os;

#[cfg(target_os = "macos")]
#[path = "mac/mod.rs"]
pub mod os;

#[cfg(target_os = "android")]
#[path = "android/mod.rs"]
pub mod os;

mod audio;
mod browse;
mod opus;
mod power;
mod privacy;
mod catcher;
mod clipboard;
mod elevate;
mod files;
mod filelog;
mod input;
mod keymap;
mod marks;
mod direct;
mod lossy;
mod menu;
mod portmap;
mod relay;
#[cfg_attr(target_os = "android", allow(dead_code))] // the app of a phone makes its pictures itself
mod picture;
mod resize;
pub mod session;
mod video;
// the Annex B conversion of macOS has no system call in it: its tests run on every system
#[cfg(all(test, not(target_os = "macos")))]
#[path = "mac/annexb.rs"]
mod mac_annexb;
