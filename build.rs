//! Windows: puts the icon and the version into the .exe files. Elsewhere
//! nothing to do (macOS takes the icon from PanoStitch.app, Linux from
//! packaging/panostitch.desktop).

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=assets/logo/panostitch.ico");
    #[cfg(windows)]
    {
        let mut r = winresource::WindowsResource::new();
        r.set_icon("assets/logo/panostitch.ico");
        // Without it only the icon is missing: no reason to stop the build
        if let Err(e) = r.compile() {
            println!("cargo:warning=the program icon could not be added: {e}");
        }
    }
}
