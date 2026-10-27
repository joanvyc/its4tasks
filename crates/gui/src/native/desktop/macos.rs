//! A Mac app needs to be an `.app` bundle, which packages provide. Making
//! one from a bare binary at run time isn't worth faking.

const WHY: &str = "on macOS, its4tasks.app comes from a package: download one from \
https://github.com/joanvyc/its4tasks/releases, or build it with `cargo packager --release` \
(see the README's Installation section)";

pub fn install() -> Result<Vec<String>, String> {
    Err(WHY.into())
}

pub fn uninstall() -> Result<Vec<String>, String> {
    Err(WHY.into())
}
