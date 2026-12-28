//! Gives the program its icon, its manifest and what Explorer says about it.
fn main() {
    println!("cargo:rerun-if-changed=res");
    let mut r = winresource::WindowsResource::new();
    r.set_icon("res/ttaskbar.ico")
        .set_manifest_file("res/smooth.manifest")
        .set("ProductName", "AT Desktop")
        .set("FileDescription", "AT Desktop")
        .set("CompanyName", "TuanPA")
        .set("OriginalFilename", "ATDesktop.exe")
        .set("InternalName", "ATDesktop")
        .set("LegalCopyright", "TuanPA, based on Smooth by the Smooth contributors, GPL-3.0");
    if let Err(e) = r.compile() {
        // The program works without it, for those who build without the resource compiler.
        println!("cargo:warning=no icon: {e}");
        return;
    }
    if std::env::var("CARGO_CFG_TARGET_ENV").is_ok_and(|e| e == "gnu") {
        only_our_manifest();
    }
}

/// MinGW adds a manifest of its own, `default-manifest.o`, and Windows may then read that one instead of ours.
/// It takes the first file of that name it finds, so it gets an empty one: the header of an object for x64 with nothing in it.
fn only_our_manifest() {
    let dir = std::path::Path::new(&std::env::var("OUT_DIR").unwrap()).join("no-manifest");
    let mut empty = [0u8; 20];
    empty[..2].copy_from_slice(&0x8664u16.to_le_bytes());
    std::fs::create_dir_all(&dir).and_then(|_| std::fs::write(dir.join("default-manifest.o"), empty)).unwrap();
    println!("cargo:rustc-link-arg-bins=-B{}", dir.display());
}
