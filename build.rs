fn main() {
    println!("cargo:rerun-if-changed=packaging/flamewake.ico");
    #[cfg(windows)]
    winresource::WindowsResource::new().set_icon("packaging/flamewake.ico").set("ProductName", "Flamewake")
        .set("FileDescription", "Flamewake").compile().unwrap();
    // The speech library asks for the version of macOS while it runs, and Rust leaves out the part of clang that answers.
    #[cfg(target_os = "macos")]
    {
        let out = std::process::Command::new("clang").arg("-print-resource-dir").output().unwrap();
        println!("cargo:rustc-link-search=native={}/lib/darwin", String::from_utf8(out.stdout).unwrap().trim());
        println!("cargo:rustc-link-lib=static=clang_rt.osx");
    }
}
