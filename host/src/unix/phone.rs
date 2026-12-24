// The roots of the file panel on a phone, the part that is no call of Android: what the app tells of the storage ( `Host.storage` ) and
// the places made of it. Android lets an app list the folders of the shared storage and nothing of the files of the other apps; with
// "all files access" it lets it all but the private folders of the other apps ( Android/data, Android/obb ). So: with that access the
// storage itself, its usual folders and each card or stick; without it only the places where files can be put - the folder of this app,
// Download, Documents - which is all the access there is.

use std::path::{Path, PathBuf};

use super::space::wire;
use crate::browse::RootKind;

/// What the app told: the access it has, the volumes of the phone.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Storage {
    /// The app has "all files access".
    pub all:     bool,
    pub volumes: Vec<Volume>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Volume {
    pub path:      PathBuf,
    pub label:     String,
    pub removable: bool,
}

/// The text of `Host.storage`: the first line `all` or `own`, then a line a mounted volume - `path`, `label`, `removable` or `primary`,
/// with a tab between. A line that is none of that is left out.
pub fn parse_storage(text: &str) -> Storage {
    let mut lines = text.lines();
    let all = lines.next().is_some_and(|l| l.trim() == "all");
    let volumes = lines
        .filter_map(|l| {
            let mut f = l.split('\t');
            let (path, label, kind) = (f.next()?, f.next()?, f.next()?);
            (path.starts_with('/') && matches!(kind, "removable" | "primary")).then(|| Volume { path: PathBuf::from(path), label: label.trim().to_string(), removable: kind == "removable" })
        })
        .collect();
    Storage { all, volumes }
}

/// A place the panel shows, before its room is asked.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Place {
    pub path:  String,
    pub label: String,
    pub kind:  RootKind,
}

/// The places: the folder of the app first, then the usual folders of the primary volume, then the volumes themselves ( with "all files
/// access" only ).
pub fn places(storage: &Storage, own: Option<&Path>) -> Vec<Place> {
    let mut out: Vec<Place> = Vec::new();
    let mut add = |path: &Path, label: &str, kind: RootKind| {
        if let Some(path) = wire(path) {
            if !out.iter().any(|p| p.path == path) {
                out.push(Place { path, label: label.to_string(), kind });
            }
        }
    };
    if let Some(own) = own {
        add(own, "AdHoc RemoteDesk", RootKind::Home);
    }
    if let Some(primary) = storage.volumes.iter().find(|v| !v.removable) {
        let folders: &[&str] = if storage.all { &["Download", "Documents", "DCIM", "Pictures", "Music", "Movies"] } else { &["Download", "Documents"] };
        for name in folders {
            add(&primary.path.join(name), if *name == "Download" { "Downloads" } else { name }, RootKind::Home);
        }
    }
    if storage.all {
        for v in &storage.volumes {
            let label = if v.label.is_empty() { if v.removable { "SD card" } else { "Phone storage" } } else { v.label.as_str() };
            add(&v.path, label, if v.removable { RootKind::Removable } else { RootKind::Disk });
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_the_app_tells() {
        let s = parse_storage("all\n/storage/emulated/0\tInternal shared storage\tprimary\n/storage/1A2B-3C4D\tSD card\tremovable\nbad\n/x\ty\tother\nrelative\tz\tprimary\n");
        assert!(s.all);
        assert_eq!(s.volumes.len(), 2);
        assert_eq!(s.volumes[1], Volume { path: "/storage/1A2B-3C4D".into(), label: "SD card".into(), removable: true });
        assert!(!parse_storage("own\n").all);
        assert!(!parse_storage("").all);
        assert!(parse_storage("").volumes.is_empty());
    }

    #[test]
    fn the_places() {
        let own = Path::new("/storage/emulated/0/Android/data/org.unirail.adhoc.remotedesk/files/Download");
        let s = parse_storage("own\n/storage/emulated/0\tInternal shared storage\tprimary\n/storage/1A2B-3C4D\tSD card\tremovable\n");
        let got = places(&s, Some(own));
        let p: Vec<(&str, &str, RootKind)> = got.iter().map(|p| (p.path.as_str(), p.label.as_str(), p.kind)).collect();
        assert_eq!(p, vec![
            ("/storage/emulated/0/Android/data/org.unirail.adhoc.remotedesk/files/Download", "AdHoc RemoteDesk", RootKind::Home),
            ("/storage/emulated/0/Download", "Downloads", RootKind::Home),
            ("/storage/emulated/0/Documents", "Documents", RootKind::Home),
        ]);
        let s = parse_storage("all\n/storage/emulated/0\tInternal shared storage\tprimary\n/storage/1A2B-3C4D\t\tremovable\n");
        let got = places(&s, None);
        let names: Vec<(&str, RootKind)> = got.iter().map(|p| (p.label.as_str(), p.kind)).collect();
        assert_eq!(names, vec![
            ("Downloads", RootKind::Home),
            ("Documents", RootKind::Home),
            ("DCIM", RootKind::Home),
            ("Pictures", RootKind::Home),
            ("Music", RootKind::Home),
            ("Movies", RootKind::Home),
            ("Internal shared storage", RootKind::Disk),
            ("SD card", RootKind::Removable),
        ]);
        assert_eq!(got[6].path, "/storage/emulated/0");
        // nothing told, nothing shown but the folder of the app
        assert!(places(&Storage::default(), None).is_empty());
        assert_eq!(places(&Storage::default(), Some(own)).len(), 1);
    }
}
