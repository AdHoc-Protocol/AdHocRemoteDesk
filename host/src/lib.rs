// The machine of AdHoc RemoteDesk: shows its desktop to a viewer page and takes its input.
//
// A library, so that the program of a computer ( src/main.rs ) and the app of a phone ( ../android, which loads it as
// libadhoc_remotedesk.so ) run the same host. protocol/ is the code AdHoc generates from D:\AdHoc\RemoteDesk\RemoteDesk.cs ( deployed there by
// D:\AdHoc\RemoteDesk\generated\RemoteDesk.md ): its modules must sit at the root of the crate as `lib` and `gen`.

extern crate alloc; // the runtime of protocol/ is written on `alloc::`

#[allow(dead_code, unused_imports, unused_variables, unused_mut, non_snake_case, non_camel_case_types, non_upper_case_globals, unreachable_code)]
#[path = "../protocol/lib/mod.rs"]
pub mod lib;

#[allow(dead_code, unused_imports, unused_variables, unused_mut, non_snake_case, non_camel_case_types, non_upper_case_globals, unreachable_code)]
#[path = "../protocol/gen/mod.rs"]
pub mod gen;

#[allow(dead_code, unused_imports, unused_variables, unused_mut, non_snake_case, non_camel_case_types, non_upper_case_globals, unreachable_code)]
mod lib_extra; // WebSocket and AdHoc Relay of the runtime: protocol/lib has only what the generated code names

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
mod opus;
mod power;
mod privacy;
mod clipboard;
mod elevate;
mod files;
mod input;
mod keymap;
mod marks;
mod direct;
mod menu;
mod portmap;
mod relay;
#[cfg_attr(target_os = "android", allow(dead_code))] // the app of a phone makes its pictures itself
mod picture;
mod resize;
pub mod session;
mod video;
