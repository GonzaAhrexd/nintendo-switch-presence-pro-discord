const ICON: &str = "public/icon/icon.ico"; // poné acá la ruta real que te mostró el comando

fn main() {
    println!("cargo:rerun-if-changed={ICON}");

    if std::env::var("CARGO_CFG_TARGET_OS").unwrap() == "windows" {
        let mut res = winresource::WindowsResource::new();
        res.set_icon(ICON);
        res.set("ProductName", "Nintendo Switch Presence Pro");
        res.set("FileDescription", "Nintendo Switch Presence Pro");
        res.compile().unwrap();
    }
}
