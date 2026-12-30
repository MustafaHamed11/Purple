//! Gives the program its icon, its manifest and what Explorer says about it.
fn main() {
    println!("cargo:rerun-if-changed=res");
    let mut r = winresource::WindowsResource::new();
    r.set_icon("res/purple.ico")
        .set_manifest_file("res/purple.manifest")
        .set("ProductName", "Purple")
        .set("FileDescription", "Purple")
        .set("CompanyName", "Purple contributors")
        .set("OriginalFilename", "purple.exe")
        .set("InternalName", "purple")
        .set("LegalCopyright", "Purple contributors, GPL-3.0");
    if let Err(e) = r.compile() {
        // The program works without it, for those who build without the resource compiler.
        println!("cargo:warning=no icon: {e}");
    }
}
