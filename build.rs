//! Build script that embeds the Windows application icon and version metadata.

fn main() -> std::io::Result<()> {
    println!("cargo:rerun-if-changed=assets/app_icon.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        winresource::WindowsResource::new()
            .set_icon("assets/app_icon.ico")
            .set("ProductName", "Genshin Pre-Farm & Resource Tracker")
            .set(
                "FileDescription",
                "Offline Genshin Impact character pre-farm & resource tracker",
            )
            .compile()?;
    }
    Ok(())
}
