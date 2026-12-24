// What the trash of Linux and of macOS share: the names. A name that is taken in the trash gets a number before its extension
// ( `report.txt`, `report 2.txt`, `report 3.txt` ), as the file managers do; a name too long to fit in the trash with its
// `.trashinfo` is shortened.

/// The name for the try number `n`: try 1 is the name itself, try 2 is `stem 2.ext`. A name that begins with a dot and has no other
/// ( `.profile` ) has no extension: `.profile 2`.
pub fn numbered(name: &str, n: u32) -> String {
    if n <= 1 {
        return name.to_string();
    }
    match name.rfind('.') {
        Some(i) if i > 0 => format!("{} {}{}", &name[..i], n, &name[i..]),
        _ => format!("{name} {n}"),
    }
}

/// The name cut to at most `max` bytes at a character edge, its extension kept when it is short ( a file name has 255 bytes at most,
/// and the trash adds `.trashinfo` and a number ).
pub fn short_name(name: &str, max: usize) -> String {
    if name.len() <= max {
        return name.to_string();
    }
    let ext = name.rfind('.').filter(|&i| i > 0 && name.len() - i <= 16).map(|i| &name[i..]).unwrap_or("");
    let mut end = max.saturating_sub(ext.len());
    while end > 0 && !name.is_char_boundary(end) {
        end -= 1;
    }
    format!("{}{}", &name[..end], ext)
}

/// The first name of `name`, `name 2`, ... that `taken` does not call taken; none after 10000 tries.
#[allow(dead_code)] // macOS uses it; Linux reserves its names in the file system
pub fn unique(name: &str, mut taken: impl FnMut(&str) -> bool) -> Option<String> {
    (1..=10_000u32).map(|n| numbered(name, n)).find(|candidate| !taken(candidate))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_go_before_the_extension() {
        assert_eq!(numbered("report.txt", 1), "report.txt");
        assert_eq!(numbered("report.txt", 2), "report 2.txt");
        assert_eq!(numbered("archive.tar.gz", 3), "archive.tar 3.gz");
        assert_eq!(numbered("README", 2), "README 2");
        assert_eq!(numbered(".profile", 2), ".profile 2");
        assert_eq!(numbered("a.b.", 4), "a.b 4.");
    }

    #[test]
    fn a_long_name_is_cut_at_a_character_edge() {
        let long = format!("{}.txt", "я".repeat(200)); // 400 bytes + 4
        let cut = short_name(&long, 100);
        assert!(cut.len() <= 100, "{}", cut.len());
        assert!(cut.ends_with(".txt"));
        assert!(cut.starts_with('я'));
        assert_eq!(short_name("short.txt", 100), "short.txt");
        // a long "extension" is no extension: it is cut as the rest
        let odd = format!("a.{}", "x".repeat(300));
        assert_eq!(short_name(&odd, 50).len(), 50);
    }

    #[test]
    fn the_first_free_name() {
        let taken = ["a.txt", "a 2.txt", "a 3.txt"];
        assert_eq!(unique("a.txt", |n| taken.contains(&n)).as_deref(), Some("a 4.txt"));
        assert_eq!(unique("b.txt", |n| taken.contains(&n)).as_deref(), Some("b.txt"));
        assert_eq!(unique("a.txt", |_| true), None);
    }
}
