//! Whether this machine has a Java that a title can use, asked once per
//! install or update: such a title then comes without its own runtime. In
//! any doubt the answer is no, and the archive that brings Java is taken.

use std::collections::HashMap;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use crate::catalog::Java;

/// The title's launcher looks in the same order and stops at the first Java
/// that is new enough, so that one alone has to have every module.
pub fn suitable(need: &Java) -> bool {
    cfg!(unix) && suitable_among(candidates(), need)
}

fn suitable_among(candidates: Vec<PathBuf>, need: &Java) -> bool {
    for java in candidates {
        let Some(mods) = modules(&java) else { continue };
        let Some(version) = mods.get("java.base").and_then(|v| major(v)) else { continue };
        if version < need.min {
            log::info!("java: {} is {version}, {} is needed", java.display(), need.min);
            continue;
        }
        let missing: Vec<_> = need.modules.iter().filter(|m| !mods.contains_key(*m)).collect();
        log::info!("java: {} is {version}, missing modules: {missing:?}", java.display());
        return missing.is_empty();
    }
    false
}

/// `$JAVA_HOME`, the Java macOS names, then `PATH`.
fn candidates() -> Vec<PathBuf> {
    let mut out = Vec::new();
    if let Some(home) = std::env::var_os("JAVA_HOME").filter(|h| !h.is_empty()) {
        out.push(PathBuf::from(home).join("bin/java"));
    }
    if cfg!(target_os = "macos")
        && let Some(home) = output(&mut Command::new("/usr/libexec/java_home"))
    {
        out.push(PathBuf::from(home.trim()).join("bin/java"));
    }
    if let Some(path) = std::env::var_os("PATH") {
        out.extend(std::env::split_paths(&path).map(|d| d.join("java")).filter(|j| {
            // macOS has this one even when Java is not installed
            !(cfg!(target_os = "macos") && j == Path::new("/usr/bin/java"))
        }));
    }
    out.retain(|j| j.is_file());
    out
}

/// What `java --list-modules` prints, `java.base@17.0.21` a line, by name.
/// Java 8 does not know the option and fails, which is an answer too.
fn modules(java: &Path) -> Option<HashMap<String, String>> {
    let out = output(Command::new(java).arg("--list-modules"))?;
    Some(out.lines().filter_map(|l| l.trim().split_once('@')).map(|(m, v)| (m.into(), v.into())).collect())
}

/// `17.0.21`, `25` and `26-ea` to 17, 25 and 26.
fn major(version: &str) -> Option<u32> {
    version.split(|c: char| !c.is_ascii_digit()).next()?.parse().ok()
}

/// A command's output if it ends well within ten seconds.
fn output(cmd: &mut Command) -> Option<String> {
    let mut child = cmd.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().ok()?;
    let mut stdout = child.stdout.take()?;
    let reader = std::thread::spawn(move || {
        let mut s = String::new();
        stdout.read_to_string(&mut s).ok().map(|_| s)
    });
    let end = Instant::now() + Duration::from_secs(10);
    loop {
        match child.try_wait() {
            Ok(Some(status)) if status.success() => return reader.join().ok()?,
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
        let good = fake("good", "echo java.base@17.0.21; echo java.desktop@17.0.21");
        let need: Java = serde_json::from_str(
            r#"{"min": 17, "modules": ["java.base", "java.desktop"], "url": "u", "sha256": "s", "size": 1}"#,
        )
        .unwrap();
        let ok = |list: &[&PathBuf]| suitable_among(list.iter().map(|p| p.to_path_buf()).collect(), &need);
        assert!(ok(&[&good]));
        assert!(ok(&[&eight, &eleven, &good]), "too old ones are passed over");
        assert!(!ok(&[&small, &good]), "the launcher would take the first, which lacks a module");
        assert!(!ok(&[&eleven]));
        assert!(!ok(&[&dir.join("none")]));
        assert!(!ok(&[]));
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
