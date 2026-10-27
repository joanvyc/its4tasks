//! The freedesktop.org way: a desktop entry in `$XDG_DATA_HOME/applications`
//! and icons in the user's hicolor theme, in `$XDG_DATA_HOME/icons`
//! (`~/.local/share` without it).

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use super::APP_ID;

const TEMPLATE: &str = include_str!("../../../assets/its4tasks.desktop.in");
const SVG: &[u8] = include_bytes!("../../../assets/icons/its4tasks.svg");
const PNGS: [(u32, &[u8]); 7] = [
    (16, include_bytes!("../../../assets/icons/16.png")),
    (32, include_bytes!("../../../assets/icons/32.png")),
    (48, include_bytes!("../../../assets/icons/48.png")),
    (64, include_bytes!("../../../assets/icons/64.png")),
    (128, include_bytes!("../../../assets/icons/128.png")),
    (256, super::ICON_256),
    (512, include_bytes!("../../../assets/icons/512.png")),
];

pub fn install() -> Result<Vec<String>, String> {
    let exe = std::env::current_exe().map_err(|e| format!("can't tell where I am: {e}"))?;
    install_into(&data_dir()?, &exe)
}

pub fn uninstall() -> Result<Vec<String>, String> {
    uninstall_from(&data_dir()?)
}

fn data_dir() -> Result<PathBuf, String> {
    directories::BaseDirs::new()
        .map(|d| d.data_dir().to_owned())
        .ok_or_else(|| "no home directory to install into".to_owned())
}

/// Every file `install_into` writes under `data`, with what goes in it
/// (`None` for the desktop entry, which is made from the executable's path).
fn files(data: &Path) -> Vec<(PathBuf, Option<&'static [u8]>)> {
    let icons = data.join("icons/hicolor");
    let mut files: Vec<_> = PNGS
        .iter()
        .map(|&(size, png)| {
            let dir = icons.join(format!("{size}x{size}/apps"));
            (dir.join(format!("{APP_ID}.png")), Some(png))
        })
        .collect();
    files.push((icons.join(format!("scalable/apps/{APP_ID}.svg")), Some(SVG)));
    files.push((data.join(format!("applications/{APP_ID}.desktop")), None));
    files
}

fn install_into(data: &Path, exe: &Path) -> Result<Vec<String>, String> {
    let exe = exe
        .to_str()
        .filter(|exe| !exe.chars().any(char::is_control))
        .ok_or_else(|| format!("can't name {} in a desktop entry", exe.display()))?;
    let entry = desktop_entry(exe);
    let mut done = Vec::new();
    for (path, bytes) in files(data) {
        let bytes = bytes.unwrap_or(entry.as_bytes());
        std::fs::create_dir_all(path.parent().expect("files are in directories"))
            .and_then(|()| std::fs::write(&path, bytes))
            .map_err(|e| format!("can't write {}: {e}", path.display()))?;
        done.push(format!("installed {}", path.display()));
    }
    refresh_caches(data);
    Ok(done)
}

fn uninstall_from(data: &Path) -> Result<Vec<String>, String> {
    let mut done = Vec::new();
    for (path, _) in files(data) {
        match std::fs::remove_file(&path) {
            Ok(()) => done.push(format!("removed {}", path.display())),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => return Err(format!("can't remove {}: {e}", path.display())),
        }
    }
    if done.is_empty() {
        done.push("nothing to remove".to_owned());
    }
    refresh_caches(data);
    Ok(done)
}

/// The desktop entry for the executable at `exe`.
fn desktop_entry(exe: &str) -> String {
    TEMPLATE
        .replace("@EXEC@", &exec(exe))
        .replace("@ICON@", APP_ID)
}

/// `exe` as an `Exec` value, by the Desktop Entry spec: quoted, with `"`,
/// `` ` ``, `$` and `\` escaped inside the quotes, then backslashes escaped
/// again as for any string value, and `%` doubled, as it starts field codes.
fn exec(exe: &str) -> String {
    let mut quoted = String::from('"');
    for c in exe.chars() {
        if matches!(c, '"' | '`' | '$' | '\\') {
            quoted.push('\\');
        }
        quoted.push(c);
    }
    quoted.push('"');
    quoted.replace('\\', r"\\").replace('%', "%%")
}

/// Brings the menu's caches up to date, if their tools are there. Failing
/// that, desktops still find the files, just later. The icon cache is only
/// refreshed if there is one: making one would hide icons that other apps
/// install later without refreshing it.
fn refresh_caches(data: &Path) {
    let run = |program: &str, args: &[&Path]| {
        let _ = Command::new(program)
            .args(args)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
    };
    run("update-desktop-database", &[&data.join("applications")]);
    let icons = data.join("icons/hicolor");
    if icons.join("icon-theme.cache").exists() {
        run(
            "gtk-update-icon-cache",
            &[Path::new("-f"), Path::new("-t"), &icons],
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line<'a>(entry: &'a str, key: &str) -> &'a str {
        entry
            .lines()
            .find_map(|l| l.strip_prefix(key)?.strip_prefix('='))
            .unwrap()
    }

    #[test]
    fn exec_is_quoted_and_escaped() {
        assert_eq!(exec("/usr/bin/its4tasks"), r#""/usr/bin/its4tasks""#);
        assert_eq!(
            exec("/home/a b/.cargo/bin/its4tasks"),
            r#""/home/a b/.cargo/bin/its4tasks""#
        );
        // Each of these gets a backslash, and backslashes are doubled after.
        assert_eq!(exec(r#"/x/"q""#), r#""/x/\\"q\\"""#);
        assert_eq!(exec("/x/$HOME`"), r#""/x/\\$HOME\\`""#);
        assert_eq!(exec(r"/x/a\b"), r#""/x/a\\\\b""#);
        assert_eq!(exec("/x/100%"), r#""/x/100%%""#);
    }

    #[test]
    fn the_entry_runs_the_executable_with_the_apps_icon() {
        let entry = desktop_entry("/opt/my apps/its4tasks");
        assert!(entry.starts_with("[Desktop Entry]\n"));
        assert_eq!(line(&entry, "Exec"), r#""/opt/my apps/its4tasks""#);
        assert_eq!(line(&entry, "Icon"), APP_ID);
        assert_eq!(line(&entry, "Type"), "Application");
        assert!(!entry.contains('@'));
    }

    #[test]
    fn uninstall_removes_what_install_wrote() {
        let data = tempfile::tempdir().unwrap();
        let data = data.path();
        let done = install_into(data, Path::new("/opt/its4tasks")).unwrap();
        assert_eq!(done.len(), files(data).len());
        for (path, bytes) in files(data) {
            let written = std::fs::read(&path).unwrap();
            if let Some(bytes) = bytes {
                assert_eq!(written, bytes);
            }
        }
        let entry = data.join(format!("applications/{APP_ID}.desktop"));
        let entry = std::fs::read_to_string(entry).unwrap();
        assert_eq!(line(&entry, "Exec"), r#""/opt/its4tasks""#);
        assert!(
            data.join(format!("icons/hicolor/48x48/apps/{APP_ID}.png"))
                .exists()
        );

        let done = uninstall_from(data).unwrap();
        assert_eq!(done.len(), files(data).len());
        assert!(files(data).iter().all(|(path, _)| !path.exists()));
        assert_eq!(uninstall_from(data).unwrap(), ["nothing to remove"]);
    }

    #[test]
    fn unnameable_executables_are_refused() {
        let data = tempfile::tempdir().unwrap();
        assert!(install_into(data.path(), Path::new("/opt/a\nb")).is_err());
        assert!(!data.path().join("applications").exists());
    }
}
