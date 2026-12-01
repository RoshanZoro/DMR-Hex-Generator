fn main() {
    println!("cargo:rerun-if-changed=assets/icon.ico");
    println!("cargo:rerun-if-changed=assets/app.manifest");
    #[cfg(windows)]
    {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("assets/icon.ico")
            .set_manifest_file("assets/app.manifest")
            .set("FileDescription", "DMR Key Generation Console")
            .set("ProductName", "DMR Key Generation Console");
        res.compile().expect("windows resources");
    }
}
