//! Gives the Windows exe its icon and version details.

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=assets/app.ico");
    // The target, not the host: this also runs when cross-compiling from macOS.
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    winresource::WindowsResource::new()
        .set_icon("assets/app.ico")
        .set("ProductName", "Wi-Fi Swap")
        .set("FileDescription", "Wi-Fi Swap")
        .set("LegalCopyright", "Copyright (c) 2026 Leonard")
        .compile()
        .expect("could not embed the Windows resources");
}
