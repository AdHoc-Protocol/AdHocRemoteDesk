// The privacy mode: the screen of the machine goes black for whoever sits at it, and its own mouse and keyboard do nothing - the
// viewer still sees and controls it. The viewer that controls turns it on ( `PrivacyRequest` ), if the user of the machine lets
// the viewers ( `--deny privacy` does not ); it goes off when that viewer no longer controls - it left, or another took the control.
// Every viewer is told of each change: `Privacy`. How the screen is covered and the input stopped is the system's: Windows only,
// `os::privacy`.

use std::sync::{Arc, Mutex};

use crate::gen::__::*;
use crate::gen::session::{actor0, Actor0, Connection};

/// The viewer that turned the mode on: the address of its connection - the mode is on while it is set.
static OWNER: Mutex<Option<usize>> = Mutex::new(None);

pub fn register() {
    actor0::working::on_receive_d::Viewer_PrivacyRequest.add(on_request);
}

/// How the mode is: on while a viewer holds it; else off, or not there at all on a system that cannot.
fn state_of(owned: bool, supported: bool) -> Machine_Privacy_State {
    if owned {
        Machine_Privacy_State::ON
    } else if supported {
        Machine_Privacy_State::OFF
    } else {
        Machine_Privacy_State::NOT_SUPPORTED
    }
}

/// Takes the lock of `OWNER`: never call it with that lock held - use `state_of` with what the guard says.
fn state() -> Machine_Privacy_State { state_of(OWNER.lock().unwrap().is_some(), supported()) }

/// Tells the viewer on `conn` how the mode is: at its login.
pub fn tell(conn: &Arc<Connection>) { send(conn, state()); }

fn send(conn: &Connection, state: Machine_Privacy_State) {
    actor0::working::transmitter::send_machine_privacy(Machine_Privacy::new(state), conn);
}

/// Every viewer is told.
fn tell_all(state: Machine_Privacy_State) {
    for conn in crate::session::viewers() {
        send(&conn, state);
    }
}

fn on_request(request: Viewer_PrivacyRequest, conn: &Connection, _actor: &Actor0) {
    if !crate::session::controls(conn) {
        return;
    }
    let mut owner = OWNER.lock().unwrap();
    if !request.on {
        if owner.take().is_some() {
            off();
            tsay!("🕶️", News, PrivacyOff);
        }
        drop(owner);
        return tell_all(state());
    }
    if owner.is_some() {
        return send(conn, Machine_Privacy_State::ON);
    }
    if !crate::session::allowed().privacy {
        // `owner` is held here: `state()` would wait for it for ever
        return send(conn, state_of(false, supported()));
    }
    if !supported() {
        return send(conn, Machine_Privacy_State::NOT_SUPPORTED);
    }
    if !on() {
        tsay!("🕶️", Bad, PrivacyFailed);
        return send(conn, Machine_Privacy_State::FAILED);
    }
    *owner = Some(conn as *const Connection as usize);
    tsay!("🕶️", News, PrivacyOn);
    drop(owner);
    tell_all(Machine_Privacy_State::ON);
}

/// The control passed, or the viewer that controlled left: the mode of a viewer that no longer controls goes off, and `viewers` -
/// those in now - are told. Called under the lock of the audience: it locks nothing of the session.
pub fn control_changed(viewers: &mut dyn Iterator<Item = &Connection>) {
    let mut owner = OWNER.lock().unwrap();
    let Some(was) = *owner else { return };
    let still = crate::session::controller().is_some_and(|c| Arc::as_ptr(&c) as usize == was);
    if still {
        return;
    }
    *owner = None;
    off();
    tsay!("🕶️", News, PrivacyOffControl);
    drop(owner);
    for conn in viewers {
        send(conn, Machine_Privacy_State::OFF);
    }
}

#[cfg(windows)]
use crate::os::privacy::{off, on, supported};

#[cfg(not(windows))]
fn supported() -> bool { false }
#[cfg(not(windows))]
fn on() -> bool { false }
#[cfg(not(windows))]
fn off() {}

#[cfg(test)]
mod tests {
    use super::*;

    /// What a viewer is told when it asks while the mode is not let: the state as it is, from the guard - no second lock of `OWNER`.
    #[test]
    fn the_state_is_told_from_what_is_known() {
        assert_eq!(state_of(true, true), Machine_Privacy_State::ON);
        assert_eq!(state_of(true, false), Machine_Privacy_State::ON);
        assert_eq!(state_of(false, true), Machine_Privacy_State::OFF);
        assert_eq!(state_of(false, false), Machine_Privacy_State::NOT_SUPPORTED);
        // `state` itself locks and unlocks: twice in a row it does not wait
        let _ = state();
        let _ = state();
        assert!(OWNER.try_lock().is_ok());
    }
}
