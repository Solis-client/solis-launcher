fn main() {
    #[cfg(windows)]
    {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("icons/icon.ico");

        let version = env!("CARGO_PKG_VERSION");
        res.set("CompanyName", "Solis");
        res.set("ProductName", "Solis");
        res.set("FileDescription", "Solis");
        res.set("LegalCopyright", "(c) 2026 Solis contributors. Based on OneClient by Polyfrost (GPL-3.0)");
        res.set("OriginalFilename", "oneclient_app.exe");
        res.set("InternalName", "oneclient_app");
        res.set("FileVersion", version);
        res.set("ProductVersion", version);

        res.compile()
            .expect("failed to embed Windows icon resource");
    }
}
