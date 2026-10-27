//! On Windows, gives its4tasks.exe its icon, which Explorer and the Start
//! Menu shortcut show. The resource is compiled into OUT_DIR and linked in;
//! nothing is written anywhere else.

fn main() {
    println!("cargo::rerun-if-changed=build.rs");
    println!("cargo::rerun-if-changed=assets/icons/its4tasks.ico");
    #[cfg(windows)]
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("assets/icons/its4tasks.ico");
        if let Err(e) = res.compile() {
            println!("cargo::warning=no icon in the executable: {e}");
        }
    }
}
