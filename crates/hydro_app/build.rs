//! Embeds the app icon and version metadata into hydrodrag.exe on Windows.
fn main() {
    println!("cargo:rerun-if-changed=../../packaging/windows/hydrodrag.ico");
    #[cfg(windows)]
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("../../packaging/windows/hydrodrag.ico")
            .set("ProductName", "Hydrodrag")
            .set("FileDescription", "Hydrodrag")
            .set("LegalCopyright", "MIT License");
        res.compile().expect("failed to embed Windows resources (icon, version info)");
    }
}
