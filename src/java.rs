//! Whether this machine has a Java that a title can use, asked once per
//! install or update: such a title then comes without its own runtime. In
//! any doubt the answer is no, and the archive that brings Java is taken.

use std::collections::HashMap;
use std::ffi::OsStr;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use crate::catalog::Java;

/// The title's launcher looks in the same order and stops at the first Java
/// that is new enough, so that one alone has to have everything.
pub fn suitable(need: &Java) -> bool {
    cfg!(unix) && suitable_among(candidates(), need)
}

fn suitable_among(candidates: Vec<PathBuf>, need: &Java) -> bool {
    for java in candidates {
        let Some(found) = ask(&java) else { continue };
        let Some(version) = found.modules.get("java.base").and_then(|v| major(v)) else { continue };
        if version < need.min {
            log::info!("java: {} is {version}, {} is needed", java.display(), need.min);
            continue;
        }
        let mut missing: Vec<&String> = need.modules.iter().filter(|m| !found.modules.contains_key(*m)).collect();
        // Arch's headless Java lists java.desktop but leaves its sound library out
        missing.extend(need.libraries.iter().filter(|l| !found.has_library(l)));
        log::info!("java: {} is {version}, missing: {missing:?}", java.display());
        return missing.is_empty();
    }
    false
}

/// `$JAVA_HOME`, the Java macOS names, then the first on `PATH`.
fn candidates() -> Vec<PathBuf> {
    let mut out = Vec::new();
    if let Some(home) = std::env::var_os("JAVA_HOME").filter(|h| !h.is_empty()) {
        out.push(PathBuf::from(home).join("bin/java"));
    }
    if cfg!(target_os = "macos")
        && let Some((home, _)) = output(&mut Command::new("/usr/libexec/java_home"))
        && !home.trim().is_empty()
    {
        out.push(PathBuf::from(home.trim()).join("bin/java"));
    }
    out.retain(|j| usable(j));
    out.extend(std::env::var_os("PATH").and_then(|p| first_on_path(&p)));
    out
}

/// Only the first: the launcher does not look past it either, so a newer Java
/// further along does not help.
fn first_on_path(path: &OsStr) -> Option<PathBuf> {
    std::env::split_paths(path).filter(|d| !d.as_os_str().is_empty()).map(|d| d.join("java")).find(|j| usable(j))
}

/// A program, and not the `/usr/bin/java` that macOS has even when Java is
/// not installed.
fn usable(java: &Path) -> bool {
    #[cfg(unix)]
    let runs = {
        use std::os::unix::fs::PermissionsExt;
        java.metadata().is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
    };
    #[cfg(not(unix))]
    let runs = java.is_file();
    runs && !(cfg!(target_os = "macos") && java == Path::new("/usr/bin/java"))
}

/// What a Java says about itself.
struct Found {
    /// name to version
    modules: HashMap<String, String>,
    /// its own folder, `java.home`
    home: Option<PathBuf>,
}

impl Found {
    fn has_library(&self, name: &str) -> bool {
        let file = format!("{}{name}{}", std::env::consts::DLL_PREFIX, std::env::consts::DLL_SUFFIX);
        self.home.as_ref().is_some_and(|h| h.join("lib").join(file).is_file())
    }
}

/// One start of Java: the modules come on stdout, `java.base@17.0.21` a line,
/// and `java.home = ...` among the settings on stderr. Java 8 does not know
/// `--list-modules` and fails, which is an answer too.
fn ask(java: &Path) -> Option<Found> {
    let (out, err) = output(Command::new(java).args(["-XshowSettings:properties", "--list-modules"]))?;
    Some(Found {
        modules: out.lines().filter_map(|l| l.trim().split_once('@')).map(|(m, v)| (m.into(), v.into())).collect(),
        home: err.lines().find_map(|l| l.trim().strip_prefix("java.home = ")).map(PathBuf::from),
    })
}

/// `17.0.21`, `25` and `26-ea` to 17, 25 and 26.
fn major(version: &str) -> Option<u32> {
    version.split(|c: char| !c.is_ascii_digit()).next()?.parse().ok()
}

/// A command's stdout and stderr if it ends well within ten seconds.
fn output(cmd: &mut Command) -> Option<(String, String)> {
    let mut child = cmd.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().ok()?;
    let stdout = reader(child.stdout.take()?);
    let stderr = reader(child.stderr.take()?);
    let end = Instant::now() + Duration::from_secs(10);
    loop {
        match child.try_wait() {
            Ok(Some(status)) if status.success() => return Some((stdout.join().ok()?, stderr.join().ok()?)),
            Ok(None) if Instant::now() < end => std::thread::sleep(Duration::from_millis(20)),
            Ok(Some(_)) => return None,
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                return None;
            }
        }
    }
}

fn reader(mut from: impl Read + Send + 'static) -> JoinHandle<String> {
    std::thread::spawn(move || {
        let mut bytes = Vec::new();
        let _ = from.read_to_end(&mut bytes);
        String::from_utf8_lossy(&bytes).into_owned()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions() {
        assert_eq!(major("17.0.21.1"), Some(17));
        assert_eq!(major("25"), Some(25));
        assert_eq!(major("26-ea"), Some(26));
        assert_eq!(major("ea"), None);
    }

    #[cfg(unix)]
    #[test]
    fn the_first_java_that_is_new_enough_decides() {
        use std::os::unix::fs::PermissionsExt;
        let dir = std::env::temp_dir().join(format!("av-java-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let fake = |name: &str, script: &str| {
            let p = dir.join(name);
            std::fs::write(&p, format!("#!/bin/sh\n{script}\n")).unwrap();
            std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o755)).unwrap();
            p
        };
        let eight = fake("8", "echo 'Unrecognized option: --list-modules' >&2; exit 1");
        let eleven = fake("11", "echo java.base@11.0.2; echo java.desktop@11.0.2");
        let small = fake("small", "echo java.base@21.0.1");
        let home = |name: &str| format!("echo '    java.home = {}' >&2", dir.join(name).display());
        let desktop = "echo java.base@17.0.21; echo java.desktop@17.0.21";
        let good = fake("good", &format!("{desktop}; {}", home("home")));
        let silent = fake("silent", &format!("{desktop}; {}", home("headless")));
        let homeless = fake("homeless", desktop);
        std::fs::create_dir_all(dir.join("home/lib")).unwrap();
        std::fs::create_dir_all(dir.join("headless/lib")).unwrap();
        let lib = if cfg!(target_os = "macos") { "libjsound.dylib" } else { "libjsound.so" };
        std::fs::write(dir.join("home/lib").join(lib), "").unwrap();
        let need: Java = serde_json::from_str(
            r#"{"min": 17, "modules": ["java.base", "java.desktop"], "libraries": ["jsound"],
                "url": "u", "sha256": "s", "size": 1}"#,
        )
        .unwrap();
        let ok = |list: &[&PathBuf]| suitable_among(list.iter().map(|p| p.to_path_buf()).collect(), &need);
        assert!(ok(&[&good]));
        assert!(ok(&[&eight, &eleven, &good]), "too old ones are passed over");
        assert!(!ok(&[&small, &good]), "the launcher would take the first, which lacks a module");
        assert!(!ok(&[&silent, &good]), "the first lacks the sound library");
        assert!(!ok(&[&homeless]), "nowhere to look for the library");
        assert!(!ok(&[&eleven]));
        assert!(!ok(&[&dir.join("none")]));
        assert!(!ok(&[]));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn only_the_first_java_on_path_counts() {
        use std::os::unix::fs::PermissionsExt;
        let dir = std::env::temp_dir().join(format!("av-java-path-{}", std::process::id()));
        for (name, mode) in [("empty", None), ("data", Some(0o644)), ("old", Some(0o755)), ("new", Some(0o755))] {
            std::fs::create_dir_all(dir.join(name)).unwrap();
            if let Some(mode) = mode {
                let java = dir.join(name).join("java");
                std::fs::write(&java, "").unwrap();
                std::fs::set_permissions(&java, std::fs::Permissions::from_mode(mode)).unwrap();
            }
        }
        let path = |names: &[&str]| std::env::join_paths(names.iter().map(|n| dir.join(n))).unwrap();
        assert_eq!(first_on_path(&path(&["empty", "data", "old", "new"])), Some(dir.join("old/java")));
        assert_eq!(first_on_path(&path(&["empty", "data"])), None);
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
