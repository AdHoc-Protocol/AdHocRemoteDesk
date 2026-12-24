// The roots of the file panel on a phone: the folder of this app, the usual folders of the shared storage, and with "all files access"
// the storage itself and each card or stick. What the app is allowed to see is asked of the app ( `Host.storage` ), the rest is made in
// ../unix/phone.rs.

use std::path::PathBuf;
use std::time::Duration;

pub use crate::browse::{Root, RootKind};
use super::phone;
use super::space::{self, Space};

/// The roots, as the wire has their paths. A place that is not there is left out; a volume that does not answer in a second and a half
/// is shown without its room.
pub fn roots() -> Vec<Root> {
    let storage = super::storage().map(|t| phone::parse_storage(&t)).unwrap_or_default();
    let own = super::DOWNLOADS.get().cloned();
    let places = phone::places(&storage, own.as_deref());
    let paths: Vec<PathBuf> = places.iter().map(|p| PathBuf::from(&p.path)).collect();
    let asked = space::spaces(&paths, Duration::from_millis(1500));
    let mut out = Vec::new();
    for (place, answer) in places.into_iter().zip(asked) {
        let (free, total) = match (answer, place.kind) {
            (Space::Gone, _) => continue,
            // a shortcut is no disk: its room is the room of the storage it is in
            (_, RootKind::Home) => (0, 0),
            (Space::Known { free, total, .. }, _) => (free, total),
            _ => (0, 0),
        };
        out.push(Root { path: place.path, label: place.label, kind: place.kind, free, total });
    }
    out
}

/// A phone has no trash that a program can use: the shared storage has none, and what an app deletes there is gone. So nothing is
/// deleted: the host answers TRASH_FAILED, and the page says so. A file is renamed, moved or copied on the phone, but not deleted.
pub fn trash(_path: &std::path::Path) -> std::io::Result<()> {
    Err(std::io::Error::new(std::io::ErrorKind::Unsupported, "a phone has no trash: nothing is deleted"))
}
