//! Embeds the Windows resources: the icon Explorer shows for the executable
//! and for `.md` files opened with MarkFast, and the version strings Task
//! Manager shows.

fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        println!("cargo:rerun-if-changed=assets/markfast.ico");
        let mut resource = winresource::WindowsResource::new();
        resource
            .set_icon("assets/markfast.ico")
            .set("ProductName", "MarkFast")
            .set("FileDescription", "MarkFast");
        if let Err(error) = resource.compile() {
            println!("cargo:warning=Windows resources not embedded: {error}");
        }
    }
}
