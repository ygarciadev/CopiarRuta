fn main() {
    let mut res = winresource::WindowsResource::new();
    res.set_icon("assets/icon.ico");
    res.set_manifest_file("assets/app.manifest");
    res.set("ProductName", "Copiar Ruta");
    res.set("FileDescription", "Copiar Ruta");
    res.set("CompanyName", "iValueTool");
    res.set("LegalCopyright", "iValueTool - ivaluetool.com");
    res.compile().expect("no se pudieron incrustar los recursos");
    println!("cargo:rerun-if-changed=assets");
}
