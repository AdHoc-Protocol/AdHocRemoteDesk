// The native library of encryption, next to the program, where it is looked for when a connection first needs it: the release of
// adhoc-crypto that adhoc-crypto.lock names, and only a file with the SHA-256 listed there. Nothing links to it: a download that
// fails only warns, and what encrypts nothing runs without it. A file that comes but is not the listed one stops the build: it is
// deleted, not kept. To trust a newer release, change the hashes in adhoc-crypto.lock ( its header tells how ).
//
//   ADHOC_CRYPTO=off          nothing is fetched
//   ADHOC_CRYPTO_URL          another place to fetch from, for the one who builds the library: its file is not the listed one, so it
//                             is not checked, unless ADHOC_CRYPTO_SHA256 gives its hash ( 64 hexadecimal digits )
//   ADHOC_CRYPTO_SHA256       the hash to check the file against, in place of the one in adhoc-crypto.lock
use sha2::{Digest, Sha256};
use std::{env, fs, path::Path, process::Command};

/// The release that is trusted, and the SHA-256 of each file of it: the lines `base <address>` and `<hash>  <name>`.
const LOCK: &str = include_str!("adhoc-crypto.lock");

fn locked_base() -> Option<&'static str> {
    LOCK.lines().find_map(|line| line.strip_prefix("base ")).map(str::trim)
}

fn locked_hash(name: &str) -> Option<&'static str> {
    LOCK.lines().find_map(|line| line.split_once("  ").filter(|(hash, file)| hash.len() == 64 && file.trim() == name).map(|(hash, _)| hash))
}

fn sha256_of(path: &Path) -> Option<String> {
    let bytes = fs::read(path).ok()?;
    Some(Sha256::digest(bytes).iter().map(|byte| format!("{byte:02x}")).collect())
}

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=adhoc-crypto.lock");
    println!("cargo:rerun-if-changed=protocol/lib/crypto.rs");
    println!("cargo:rerun-if-env-changed=ADHOC_CRYPTO");
    println!("cargo:rerun-if-env-changed=ADHOC_CRYPTO_URL");
    println!("cargo:rerun-if-env-changed=ADHOC_CRYPTO_SHA256");
    if env::var("ADHOC_CRYPTO").as_deref() == Ok("off") {
        return;
    }
    let var = |name: &str| env::var(name).unwrap_or_default();
    let (os, ext) = match (var("CARGO_CFG_TARGET_OS").as_str(), var("CARGO_CFG_TARGET_ENV").as_str()) {
        ("windows", _) => ("win", "dll"),
        ("macos", _) => ("osx", "dylib"),
        ("freebsd", _) => ("freebsd", "so"),
        ("linux", "musl") => ("linux-musl", "so"),
        ("linux", _) => ("linux", "so"),
        _ => return,
    };
    let arch = match var("CARGO_CFG_TARGET_ARCH").as_str() {
        "x86_64" => "x64",
        "aarch64" => "arm64",
        "x86" => "x86",
        "arm" => "arm",
        "riscv64" => "riscv64",
        _ => return,
    };
    // <target>/<profile>/build/<package>/out, or deeper in a newer layout of cargo: the program is in the folder above `build`
    let out = var("OUT_DIR");
    let Some(program) = Path::new(&out).ancestors().find(|p| p.file_name().is_some_and(|n| n == "build")).and_then(Path::parent) else { return };
    let file = program.join(format!("libadhoc-crypto-0.1.{ext}"));
    let name = format!("adhoc-crypto-{os}-{arch}.{ext}");

    // where from, and the hash the file must have: the ones of adhoc-crypto.lock, unless the developer names his own
    let own = env::var("ADHOC_CRYPTO_URL").ok().filter(|url| !url.is_empty());
    let from = own.clone().unwrap_or_else(|| locked_base().expect("adhoc-crypto.lock has no line `base <address>`").to_string());
    let url = format!("{}/{name}", from.trim_end_matches('/'));
    let want = match env::var("ADHOC_CRYPTO_SHA256").ok().filter(|hash| !hash.is_empty()) {
        Some(hash) => {
            let hash = hash.trim().to_ascii_lowercase();
            assert!(hash.len() == 64 && hash.bytes().all(|b| b.is_ascii_hexdigit()), "ADHOC_CRYPTO_SHA256 is `{hash}`: it must be 64 hexadecimal digits, the SHA-256 of {name}");
            Some(hash)
        }
        None if own.is_some() => {
            println!("cargo:warning=ADHOC_CRYPTO_URL is set: {name} from {url} is not checked. Give its hash in ADHOC_CRYPTO_SHA256 to check it.");
            None
        }
        None => match locked_hash(&name) {
            Some(hash) => Some(hash.to_string()),
            None => {
                println!("cargo:warning=adhoc-crypto.lock has no hash of {name}, so it is not fetched. Encryption needs the native library: build it, or add its hash.");
                return;
            }
        },
    };

    // the file that is there already is the right one, or it is replaced
    if want.is_some() && sha256_of(&file) == want {
        return;
    }
    // a network that drops a moment is tried again; what curl said goes into the warning. The file is written beside its place and
    // moved there when it is checked: a file that is not the listed one never stands where the program looks for it.
    let part = program.join(format!("libadhoc-crypto-0.1.{ext}.part"));
    let fetched = Command::new("curl").args(["-fsSL", "--retry", "3", "--retry-delay", "2", "--connect-timeout", "20", "-o"]).arg(&part).arg(&url).output();
    if !fetched.as_ref().is_ok_and(|o| o.status.success()) {
        let _ = fs::remove_file(&part);
        let _ = fs::remove_file(&file);
        let said = fetched.map(|o| String::from_utf8_lossy(&o.stderr).trim().replace('\n', " ")).unwrap_or_else(|e| e.to_string());
        println!("cargo:warning=Encryption needs the native library, and it did not come from {url}: {said}");
        return;
    }
    if let Some(want) = want {
        let got = sha256_of(&part).unwrap_or_default();
        if got != want {
            let _ = fs::remove_file(&part);
            let _ = fs::remove_file(&file);
            panic!(
                "\n\nthe native library of encryption from {url} is not the file that this repository trusts.\n  SHA-256 of the file that came: {got}\n  SHA-256 that is trusted:       {want}\n\
                 The file was deleted. The release of adhoc-crypto was probably built again. If you trust the new one, put its hash in host/adhoc-crypto.lock\n\
                 (the header of that file tells how), or name your own library with ADHOC_CRYPTO_URL and ADHOC_CRYPTO_SHA256. Without the library: ADHOC_CRYPTO=off.\n"
            );
        }
    }
    let _ = fs::remove_file(&file);
    if let Err(e) = fs::rename(&part, &file) {
        let _ = fs::remove_file(&part);
        println!("cargo:warning=Encryption needs the native library, and {} did not take it: {e}", file.display());
    }
}
