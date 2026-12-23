fn main() {
    println!("cargo:rerun-if-changed=assets/icon.ico");
    println!("cargo:rerun-if-changed=build.rs");

    #[cfg(target_os = "windows")]
    {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("assets/icon.ico");
        let version = env!("CARGO_PKG_VERSION");
        res.set("FileDescription", "Open AG Patcher");
        res.set("FileVersion", version);
        res.set("ProductName", "Open AG Patcher");
        res.set("ProductVersion", version);
        res.set("OriginalFilename", "open-ag-patcher.exe");
        res.set("InternalName", "open_ag_patcher");
        res.set("CompanyName", "avencores");
        res.set("LegalCopyright", "GPL-3.0-only");
        if let Err(err) = res.compile() {
            panic!("failed to embed Windows resources (icon/version): {err}");
        }
    }
}
