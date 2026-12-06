//! Gives `cartouche.exe` a Windows version resource and an application
//! manifest, so Windows and security software can tell what it is and who
//! made it. Does nothing when building for any other system.

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=cartouche.exe.manifest");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let mut res = tauri_winres::WindowsResource::new();
    // FileVersion, ProductVersion and the numeric versions come from
    // CARGO_PKG_VERSION (tauri-winres's defaults), so set-version covers them.
    res.set("CompanyName", "Knownframe")
        .set("ProductName", "Cartouche")
        .set(
            "FileDescription",
            "Cartouche command line (mod manager for Wonderdraft)",
        )
        .set(
            "LegalCopyright",
            "Copyright (c) 2026 thekannen. MIT License.",
        )
        .set("OriginalFilename", "cartouche.exe")
        .set("InternalName", "cartouche.exe")
        .set_manifest_file("cartouche.exe.manifest");
    // `compile` links the resource into bin targets only, not integration tests.
    res.compile()
        .expect("compile cartouche.exe's Windows resource");
}
