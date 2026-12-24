// The catcher: a small window in a corner of a display of the machine that takes the files dragged onto it - by the viewer, whose mouse
// drags them in Explorer - as the files the machine serves, as if its user had copied them: the page is told ( `ClipboardFiles` ) and
// asks for them when its user pastes. The viewer that controls turns it on ( `CatcherRequest` ), if the user of the machine lets files
// go ( `--deny files` or `--deny clipboard` does not ); it goes off when that viewer asks, or no longer controls - it left, or another
// took the control. How the window takes a drop is the system's: Windows only, `os::catcher`.

use std::path::PathBuf;
use std::sync::Mutex;

use crate::console::Tone;
use crate::filelog::{self, Act, Who};
use crate::gen::__::*;
use crate::gen::session::{actor0, Actor0, Connection};

/// The viewer that turned the catcher on: the address of its connection.
static OWNER: Mutex<Option<usize>> = Mutex::new(None);

pub fn register() {
    actor0::working::on_receive_d::Viewer_CatcherRequest.add(on_request);
}

fn on_request(request: Viewer_CatcherRequest, conn: &Connection, _actor: &Actor0) {
    if !crate::session::controls(conn) {
        return;
    }
    let who = Who::of(conn);
    let mut owner = OWNER.lock().unwrap();
    if !request.on() {
        if owner.take().is_some() {
            off();
            filelog::event(&who, Act::Other, "🪣", Tone::Quiet, "turned the catcher off".into());
        }
        return;
    }
    let allowed = crate::session::allowed();
    if !allowed.files || !allowed.clipboard {
        return filelog::refused(&who, "🪣", "asked for the catcher: refused - the user of this machine does not let files go".into());
    }
    let Some(display) = crate::os::video::displays().into_iter().find(|d| d.screen == request.screen()) else {
        return filelog::refused(&who, "🪣", format!("asked for the catcher: no display {}", request.screen()));
    };
    if !on(&display) {
        *owner = None;
        return filelog::refused(&who, "🪣", format!("asked for the catcher: it cannot be put on display {}", request.screen()));
    }
    *owner = Some(conn as *const Connection as usize);
    filelog::event(&who, Act::Other, "🪣", Tone::News, format!("turned the catcher on, on display {}: files dragged onto it go to the viewer", request.screen()));
}

/// The control passed, or the viewer that controlled left: the catcher of a viewer that no longer controls goes. Called under the lock
/// of the audience: it locks nothing of the session.
pub fn control_changed() {
    let mut owner = OWNER.lock().unwrap();
    let Some(was) = *owner else { return };
    if crate::session::controller().is_some_and(|c| std::sync::Arc::as_ptr(&c) as usize == was) {
        return;
    }
    *owner = None;
    off();
    filelog::note("🪣", Tone::Quiet, "", "the catcher is off: the viewer that turned it on no longer controls".into());
}

/// Files fell on the window: they are the ones the machine serves now, exactly as if its user had copied them.
fn dropped(paths: Vec<PathBuf>) {
    // by the viewer that controls: it gets them when it pastes
    let who = crate::session::controller().map(|c| Who::of(&c));
    let list = paths.iter().map(|p| p.display().to_string()).collect::<Vec<_>>().join(", ");
    let text = format!("{} dropped on the catcher: {list}", paths.len());
    match who {
        Some(who) => filelog::event(&who, Act::Other, "🪣", Tone::News, text),
        None => filelog::note("🪣", Tone::News, "", text),
    }
    crate::clipboard::files_changed(paths);
}

#[cfg(windows)]
fn on(display: &crate::os::video::Display) -> bool { crate::os::catcher::show(display, dropped) }
#[cfg(windows)]
fn off() { crate::os::catcher::hide() }

#[cfg(not(windows))]
fn on(_: &crate::os::video::Display) -> bool {
    let _ = dropped; // of the systems that have the window
    false
}
#[cfg(not(windows))]
fn off() {}
