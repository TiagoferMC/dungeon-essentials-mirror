fn main() {
    #[cfg(target_os = "linux")]
    {
        println!("cargo:rustc-link-lib=X11");

        if std::env::var("PROFILE").as_deref() == Ok("debug") {
            println!("cargo:rustc-link-arg=-Wl,--export-dynamic");
            println!("cargo:rustc-link-arg=-Wl,--no-gc-sections");
        }
    }
}
