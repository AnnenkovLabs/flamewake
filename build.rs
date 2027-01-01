fn main() {
    println!("cargo:rerun-if-changed=packaging/flamewake.ico");
    #[cfg(windows)]
    winresource::WindowsResource::new().set_icon("packaging/flamewake.ico").set("ProductName", "Flamewake")
        .set("FileDescription", "Flamewake").compile().unwrap();
}
