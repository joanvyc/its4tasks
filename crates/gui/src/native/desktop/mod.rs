//! `its4tasks --install-desktop`: a menu entry and icon for the current
//! user, pointing at the binary that ran it, which `cargo install` doesn't
//! give. `--uninstall-desktop` removes exactly what it wrote. Nothing here
//! needs root. Packages (see the README) bring their own entry instead.

#[cfg(any(
    target_os = "linux",
    target_os = "freebsd",
    target_os = "openbsd",
    target_os = "netbsd",
    target_os = "dragonfly"
))]
#[path = "linux.rs"]
mod platform;
#[cfg(target_os = "macos")]
#[path = "macos.rs"]
mod platform;
#[cfg(windows)]
#[path = "windows.rs"]
mod platform;

/// The app's id: the name of its desktop entry and icons, and its window's
/// Wayland app id, which is how the desktop matches a window to its entry.
pub const APP_ID: &str = "io.github.joanvyc.its4tasks";

/// The window's icon, also the 256 px one installed.
pub const ICON_256: &[u8] = include_bytes!("../../../assets/icons/256.png");

/// Installs the entry and icons, and says what was written, a line per file.
pub fn install() -> Result<Vec<String>, String> {
    platform::install()
}

/// Removes what `install` writes, and says what was removed.
pub fn uninstall() -> Result<Vec<String>, String> {
    platform::uninstall()
}
