//! `its4tasks --install-desktop` and `--uninstall-desktop`, run as a user
//! would, into a throwaway `XDG_DATA_HOME`.
#![cfg(target_os = "linux")]

use std::path::Path;
use std::process::Command;

const APP_ID: &str = "io.github.joanvyc.its4tasks";

fn run(flag: &str, home: &Path) -> String {
    let out = Command::new(env!("CARGO_BIN_EXE_its4tasks"))
        .arg(flag)
        .env("HOME", home)
        .env("XDG_DATA_HOME", home.join("data"))
        .output()
        .unwrap();
    assert!(out.status.success(), "{flag}: {out:?}");
    String::from_utf8(out.stdout).unwrap()
}

#[test]
fn install_then_uninstall_leaves_nothing_behind() {
    let home = tempfile::tempdir().unwrap();
    let data = home.path().join("data");
    let entry = data.join(format!("applications/{APP_ID}.desktop"));
    let svg = data.join(format!("icons/hicolor/scalable/apps/{APP_ID}.svg"));
    let png = data.join(format!("icons/hicolor/256x256/apps/{APP_ID}.png"));

    let installed = run("--install-desktop", home.path());
    for path in [&entry, &svg, &png] {
        assert!(path.exists(), "{}", path.display());
        assert!(installed.contains(&format!("installed {}", path.display())));
    }
    let text = std::fs::read_to_string(&entry).unwrap();
    let exe = format!("Exec=\"{}\"\n", env!("CARGO_BIN_EXE_its4tasks"));
    assert!(text.contains(&exe), "{text}");
    assert!(text.contains(&format!("Icon={APP_ID}\n")), "{text}");

    let removed = run("--uninstall-desktop", home.path());
    assert_eq!(removed.lines().count(), installed.lines().count());
    for path in [&entry, &svg, &png] {
        assert!(!path.exists(), "{}", path.display());
    }
    let left: Vec<_> = walk(&data)
        .into_iter()
        .filter(|p| p.to_string_lossy().contains(APP_ID))
        .collect();
    assert!(left.is_empty(), "{left:?}");
}

fn walk(dir: &Path) -> Vec<std::path::PathBuf> {
    let mut files = Vec::new();
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            files.extend(walk(&path));
        } else {
            files.push(path);
        }
    }
    files
}
