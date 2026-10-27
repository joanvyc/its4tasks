//! A Start Menu shortcut, in the user's own Start Menu folder. The icon is
//! the executable's, which `build.rs` puts in it.

use std::path::PathBuf;

fn shortcut() -> Result<PathBuf, String> {
    directories::BaseDirs::new()
        .map(|d| {
            d.config_dir()
                .join(r"Microsoft\Windows\Start Menu\Programs\its4tasks.lnk")
        })
        .ok_or_else(|| "no user folder to install into".to_owned())
}

pub fn install() -> Result<Vec<String>, String> {
    let exe = std::env::current_exe().map_err(|e| format!("can't tell where I am: {e}"))?;
    let lnk = shortcut()?;
    if let Some(dir) = lnk.parent() {
        std::fs::create_dir_all(dir).map_err(|e| format!("can't create {}: {e}", dir.display()))?;
    }
    mslnk::ShellLink::new(&exe)
        .and_then(|link| link.create_lnk(&lnk))
        .map_err(|e| format!("can't write {}: {e}", lnk.display()))?;
    Ok(vec![format!("installed {}", lnk.display())])
}

pub fn uninstall() -> Result<Vec<String>, String> {
    let lnk = shortcut()?;
    match std::fs::remove_file(&lnk) {
        Ok(()) => Ok(vec![format!("removed {}", lnk.display())]),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(vec!["nothing to remove".into()]),
        Err(e) => Err(format!("can't remove {}: {e}", lnk.display())),
    }
}
