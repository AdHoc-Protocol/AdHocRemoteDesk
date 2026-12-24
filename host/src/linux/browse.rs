// The roots of the file panel on Linux: the home folder of the user with its Desktop, Downloads, Documents and Pictures, the root
// `/`, and the real disks of the table of mounts - removable ones under /media, disks of the network. The host is the user itself: no
// other account to find, `$HOME` and `~/.config/user-dirs.dirs` are its own.

use std::path::{Path, PathBuf};
use std::time::Duration;

pub use crate::browse::{Root, RootKind};
use super::space::{self, Space};
pub use super::trash::trash;

/// The roots, as the wire has their paths. Folders that are not there are left out; a disk that does not answer in a second and a half
/// is shown without its room.
pub fn roots() -> Vec<Root> {
    let mounts = std::fs::read_to_string("/proc/self/mounts").map(|t| parse_mounts(&t)).unwrap_or_default();
    let places = dirs::home_dir().map(|h| places(&h, &std::fs::read_to_string(config_dir(&h).join("user-dirs.dirs")).unwrap_or_default())).unwrap_or_default();
    let disks = disks(mounts, removable);
    // all asked at once: the shortcuts too ( a home on a network disk may sleep )
    let mut paths: Vec<PathBuf> = places.iter().map(|(_, p)| p.clone()).collect();
    paths.extend(disks.iter().map(|d| PathBuf::from(&d.path)));
    let asked = space::spaces(&paths, Duration::from_millis(1500));
    let (for_places, for_disks) = asked.split_at(places.len());
    let mut out = Vec::new();
    for ((label, path), answer) in places.into_iter().zip(for_places) {
        if *answer == Space::Gone {
            continue;
        }
        if let Some(path) = space::wire(&path) {
            out.push(Root { path, label, kind: RootKind::Home, free: 0, total: 0 });
        }
    }
    for (disk, answer) in disks.into_iter().zip(for_disks) {
        let (free, total) = match answer {
            Space::Gone => continue,
            Space::Slow => (0, 0),
            // a file system with no room at all is no disk to put files on ( `/` is shown whatever it says )
            Space::Known { total: 0, .. } if disk.path != "/" => continue,
            Space::Known { free, total, .. } => (*free, *total),
        };
        out.push(Root { path: disk.path, label: disk.label, kind: disk.kind, free, total });
    }
    out
}

/// The folder of the configuration of the user: `$XDG_CONFIG_HOME` when it is an absolute path, else `~/.config`.
fn config_dir(home: &Path) -> PathBuf {
    std::env::var_os("XDG_CONFIG_HOME").map(PathBuf::from).filter(|p| p.is_absolute()).unwrap_or_else(|| home.join(".config"))
}

/// The places of the user: the home folder, then Desktop, Downloads, Documents, Pictures as `user-dirs.dirs` ( its text ) names them,
/// else where they are by default.
pub fn places(home: &Path, user_dirs_text: &str) -> Vec<(String, PathBuf)> {
    let named = space::user_dirs(user_dirs_text, home);
    let mut out = vec![("Home".to_string(), home.to_path_buf())];
    for (key, label, default) in [("DESKTOP", "Desktop", "Desktop"), ("DOWNLOAD", "Downloads", "Downloads"), ("DOCUMENTS", "Documents", "Documents"), ("PICTURES", "Pictures", "Pictures")] {
        let path = match named.iter().find(|(k, _)| k == key) {
            Some((_, p)) => p.clone(),
            // the file names the folders that are on; one that lacks in it has no folder
            None if named.is_empty() => home.join(default),
            None => continue,
        };
        if !out.iter().any(|(_, p)| *p == path) {
            out.push((label.to_string(), path));
        }
    }
    out
}

/// A line of the table of mounts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mount {
    pub source: String,
    pub point:  String,
    pub fs:     String,
    pub options: String,
}

/// The table of mounts of the system ( `/proc/self/mounts` ) as lines. The system writes a space, a tab, a new line and a backslash
/// in a field as `\040`, `\011`, `\012`, `\134`.
pub fn parse_mounts(text: &str) -> Vec<Mount> {
    text.lines()
        .filter_map(|line| {
            let mut f = line.split(' ');
            let (source, point, fs, options) = (f.next()?, f.next()?, f.next()?, f.next().unwrap_or(""));
            Some(Mount { source: unescape(source), point: unescape(point), fs: fs.to_string(), options: options.to_string() })
        })
        .collect()
}

fn unescape(field: &str) -> String {
    let b = field.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'\\' && i + 3 < b.len() && b[i + 1..i + 4].iter().all(|c| (b'0'..=b'7').contains(c)) {
            out.push(((b[i + 1] - b'0') << 6) | ((b[i + 2] - b'0') << 3) | (b[i + 3] - b'0'));
            i += 4;
        } else {
            out.push(b[i]);
            i += 1;
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// File systems that are no disk: the kernel's, the desktop's, the containers'.
const PSEUDO: &[&str] = &[
    "proc", "sysfs", "devtmpfs", "devpts", "cgroup", "cgroup2", "securityfs", "debugfs", "tracefs", "configfs", "fusectl", "pstore", "bpf", "mqueue",
    "hugetlbfs", "autofs", "binfmt_misc", "efivarfs", "nsfs", "ramfs", "rpc_pipefs", "selinuxfs", "binderfs", "squashfs", "overlay", "aufs", "devfs",
    "fuse.gvfsd-fuse", "fuse.portal", "fuse.lxcfs", "fuse.snapfuse", "fuse.xwayland", "fuse.gdfuse", "rootfs", "tmpfs", "fuse.pcloudfs",
];

/// Network file systems.
const NETWORK: &[&str] = &["nfs", "nfs4", "cifs", "smb3", "smbfs", "afs", "ceph", "glusterfs", "davfs", "lustre", "ncpfs", "fuse.sshfs", "fuse.rclone", "fuse.s3fs", "fuse.davfs2", "fuse.gcsfuse"];

/// Parts of the tree where a mount is the system's own, not a place for the user.
const SYSTEM: &[&str] = &["/proc", "/sys", "/dev", "/run", "/snap", "/boot", "/etc", "/usr", "/var/lib", "/var/log", "/var/snap", "/var/cache", "/tmp", "/lib", "/lib64", "/bin", "/sbin"];

/// Where the desktops put what is plugged in.
fn media(point: &str) -> bool { point.starts_with("/media/") || point.starts_with("/run/media/") || point == "/media" }

fn under(point: &str, folder: &str) -> bool { point == folder || point.strip_prefix(folder).is_some_and(|rest| rest.starts_with('/')) }

/// A disk to show: where it is, what it is, what kind.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Disk {
    pub path:  String,
    pub label: String,
    pub kind:  RootKind,
}

/// The disks of the table: `/` first, then the others in the order of the table. Left out: the file systems of the kernel and of the
/// containers, the system's own places, a second mount of a device that is shown, mounts that are no folder at all ( the table of a
/// container has files in it: /etc/hosts ). `removable( device )` tells a block device the system calls removable.
pub fn disks(mounts: Vec<Mount>, removable: impl Fn(&str) -> bool) -> Vec<Disk> {
    let mut out: Vec<Disk> = Vec::new();
    let mut seen: Vec<(String, String)> = Vec::new(); // ( source, point ) of the disks shown
    // the last mount on a point is the one that shows
    let mut last: Vec<Mount> = Vec::new();
    for m in mounts {
        last.retain(|x| x.point != m.point);
        last.push(m);
    }
    for m in last {
        let root = m.point == "/";
        if !m.point.starts_with('/') || space::wire(Path::new(&m.point)).is_none() {
            continue;
        }
        let net = NETWORK.contains(&m.fs.as_str());
        let optical = m.fs == "iso9660" || m.fs == "udf";
        let plugged = media(&m.point) || m.point.starts_with("/mnt/");
        // `/` of a container is an overlay: it is the folder the user sees
        if !root {
            if PSEUDO.contains(&m.fs.as_str()) && !(m.fs == "tmpfs" && plugged) {
                continue;
            }
            if SYSTEM.iter().any(|s| under(&m.point, s)) && !media(&m.point) {
                continue;
            }
        }
        // a device mounted twice - btrfs subvolumes, a bind - is one disk: the first mount of it shows
        let block = m.source.starts_with("/dev/");
        if !root && block && seen.iter().any(|(s, _)| *s == m.source) {
            continue;
        }
        let kind = if root {
            RootKind::Disk
        } else if net {
            RootKind::Network
        } else if optical {
            RootKind::Optical
        } else if media(&m.point) || (block && removable(&m.source)) {
            RootKind::Removable
        } else {
            RootKind::Disk
        };
        let label = if root {
            "File system".to_string()
        } else if net {
            m.source.clone()
        } else {
            m.point.rsplit('/').next().filter(|n| !n.is_empty()).unwrap_or(&m.point).to_string()
        };
        seen.push((m.source.clone(), m.point.clone()));
        let disk = Disk { path: space::wire(Path::new(&m.point)).unwrap_or_default(), label, kind };
        if root {
            out.insert(0, disk);
        } else {
            out.push(disk);
        }
    }
    // a table with no `/` ( a chroot, a sandbox ): the root of the tree is there all the same
    if out.first().is_none_or(|d| d.path != "/") {
        out.insert(0, Disk { path: "/".into(), label: "File system".into(), kind: RootKind::Disk });
    }
    out
}

/// A block device that the system says is removable: `/sys/class/block/sdb1/removable` is there for a disk only - a partition has the
/// flag in the disk above it, `../removable`.
fn removable(device: &str) -> bool {
    let Some(name) = Path::new(device).file_name().and_then(|n| n.to_str()) else { return false };
    std::fs::read_to_string(format!("/sys/class/block/{name}/removable"))
        .or_else(|_| std::fs::read_to_string(format!("/sys/class/block/{name}/../removable")))
        .is_ok_and(|v| v.trim() == "1")
}

#[cfg(test)]
mod tests {
    use super::*;

    const TABLE: &str = "\
sysfs /sys sysfs rw,nosuid,nodev,noexec,relatime 0 0
proc /proc proc rw,nosuid,nodev,noexec,relatime 0 0
udev /dev devtmpfs rw,nosuid,relatime,size=8000k 0 0
tmpfs /run tmpfs rw,nosuid,nodev,noexec,relatime 0 0
/dev/nvme0n1p2 / ext4 rw,relatime 0 0
securityfs /sys/kernel/security securityfs rw 0 0
tmpfs /dev/shm tmpfs rw,nosuid,nodev 0 0
cgroup2 /sys/fs/cgroup cgroup2 rw 0 0
/dev/nvme0n1p1 /boot/efi vfat rw 0 0
/dev/nvme0n1p2 /var/lib/docker/btrfs btrfs rw 0 0
/dev/loop3 /snap/core/1 squashfs ro 0 0
/dev/nvme0n1p3 /home ext4 rw 0 0
/dev/sdb1 /media/ann/MY\\040STICK vfat rw 0 0
/dev/sdb1 /media/ann/MY\\040STICK vfat rw 0 0
/dev/sda1 /mnt/data ext4 rw 0 0
/dev/sdc1 /mnt/data/again ntfs3 rw 0 0
server:/export/share /mnt/share nfs4 rw 0 0
//nas/photos /mnt/photos cifs rw 0 0
me@host:/ /mnt/ssh fuse.sshfs rw 0 0
/dev/sr0 /run/media/ann/DISC iso9660 ro 0 0
gvfsd-fuse /run/user/1000/gvfs fuse.gvfsd-fuse rw 0 0
tmpfs /mnt/ram tmpfs rw 0 0
/dev/nvme0n1p2 /etc/hosts ext4 rw 0 0
";

    fn shown(removable: impl Fn(&str) -> bool) -> Vec<(String, String, RootKind)> {
        disks(parse_mounts(TABLE), removable).into_iter().map(|d| (d.path, d.label, d.kind)).collect()
    }

    #[test]
    fn the_table_of_mounts() {
        let m = parse_mounts("/dev/sdb1 /media/ann/MY\\040STICK vfat rw,nosuid 0 0\nbad\n\n/dev/sdc /tmp/a\\134b\\011c ext4 rw 0 0\n");
        assert_eq!(m.len(), 2);
        assert_eq!(m[0], Mount { source: "/dev/sdb1".into(), point: "/media/ann/MY STICK".into(), fs: "vfat".into(), options: "rw,nosuid".into() });
        assert_eq!(m[1].point, "/tmp/a\\b\tc");
        // a field cut short by the end of the line, a stray backslash
        assert_eq!(unescape("a\\0"), "a\\0");
        assert_eq!(unescape("\\"), "\\");
    }

    #[test]
    fn the_disks() {
        let got = shown(|dev| dev == "/dev/sdc1");
        let kinds: Vec<(&str, &str, RootKind)> = got.iter().map(|(p, l, k)| (p.as_str(), l.as_str(), *k)).collect();
        assert_eq!(kinds, vec![
            ("/", "File system", RootKind::Disk),
            ("/home", "home", RootKind::Disk),
            ("/media/ann/MY STICK", "MY STICK", RootKind::Removable),
            ("/mnt/data", "data", RootKind::Disk),
            ("/mnt/data/again", "again", RootKind::Removable),
            ("/mnt/share", "server:/export/share", RootKind::Network),
            ("/mnt/photos", "//nas/photos", RootKind::Network),
            ("/mnt/ssh", "me@host:/", RootKind::Network),
            ("/run/media/ann/DISC", "DISC", RootKind::Optical),
            ("/mnt/ram", "ram", RootKind::Disk),
        ]);
    }

    #[test]
    fn a_container_and_a_chroot() {
        // the root of a container is an overlay: it is shown
        let c = parse_mounts("overlay / overlay rw 0 0\nproc /proc proc rw 0 0\ntmpfs /dev tmpfs rw 0 0\n/dev/sda1 /etc/resolv.conf ext4 rw 0 0\n");
        let d = disks(c, |_| false);
        assert_eq!(d, vec![Disk { path: "/".into(), label: "File system".into(), kind: RootKind::Disk }]);
        // no `/` in the table
        let d = disks(parse_mounts("proc /proc proc rw 0 0\n"), |_| false);
        assert_eq!(d.len(), 1);
        assert_eq!(d[0].path, "/");
        // a mount that stands over another: the last one shows
        let d = disks(parse_mounts("/dev/sda1 / ext4 rw 0 0\n/dev/sdb1 /mnt/x ext4 rw 0 0\n/dev/sdc1 /mnt/x vfat rw 0 0\n"), |_| false);
        assert_eq!(d.iter().map(|d| d.path.as_str()).collect::<Vec<_>>(), vec!["/", "/mnt/x"]);
    }

    #[test]
    fn the_places_of_a_user() {
        let home = Path::new("/home/ann");
        let p = places(home, "XDG_DESKTOP_DIR=\"$HOME/Рабочий стол\"\nXDG_DOWNLOAD_DIR=\"$HOME/Загрузки\"\nXDG_DOCUMENTS_DIR=\"$HOME\"\n");
        let p: Vec<(&str, &str)> = p.iter().map(|(l, p)| (l.as_str(), p.to_str().unwrap())).collect();
        // Documents is home itself: XDG's "none"; Pictures is not in the file
        assert_eq!(p, vec![("Home", "/home/ann"), ("Desktop", "/home/ann/Рабочий стол"), ("Downloads", "/home/ann/Загрузки")]);
        // no file: the English names
        let p = places(home, "");
        assert_eq!(p.iter().map(|(l, _)| l.as_str()).collect::<Vec<_>>(), vec!["Home", "Desktop", "Downloads", "Documents", "Pictures"]);
        assert_eq!(p[4].1, Path::new("/home/ann/Pictures"));
    }

    /// The real machine: `/` is there first, every path is in the wire form, the home of the user is there.
    #[test]
    fn the_roots_of_this_machine() {
        let r = roots();
        assert!(!r.is_empty());
        let disk = r.iter().find(|r| r.kind == RootKind::Disk && r.path == "/").expect("the root of the tree");
        assert!(disk.total > 0 && disk.free <= disk.total);
        for root in &r {
            assert_eq!(space::wire(Path::new(&root.path)).as_deref(), Some(root.path.as_str()), "{}", root.path);
            assert!(!root.label.is_empty());
            if root.kind == RootKind::Home {
                assert!(Path::new(&root.path).is_dir());
            }
        }
        let paths: std::collections::HashSet<&str> = r.iter().map(|r| r.path.as_str()).collect();
        assert_eq!(paths.len(), r.len(), "a path twice");
    }
}
