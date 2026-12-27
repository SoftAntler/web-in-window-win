fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("assets/icon.ico");
        res.set("ProductName", "Web in Window");
        res.set("FileDescription", "Lightweight Floating WebView2 Window");
        res.set("CompanyName", "SoftAntler");
        res.set("LegalCopyright", "Copyright (c) 2026 SoftAntler");
        res.set("OriginalFilename", "web-in-window.exe");
        res.set("InternalName", "web-in-window");
        res.compile().expect("failed to compile Windows resources");
    }
    println!("cargo:rerun-if-changed=assets/icon.ico");
}
