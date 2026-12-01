fn main() {
    #[cfg(target_os = "linux")]
    if std::env::var("PROFILE").as_deref() == Ok("debug") {
        let manifest_dir = std::env::var("CARGO_MANIFEST_DIR").unwrap();
        let out_dir = std::env::var("OUT_DIR").unwrap();
        let app_bin = format!("{manifest_dir}/../target/debug/app");
        println!("cargo:rerun-if-changed={app_bin}");

        if std::path::Path::new(&app_bin).exists() {
            let output = std::process::Command::new("nm")
                .args(["-D", "--defined-only", "-P", &app_bin])
                .output()
                .expect("failed to run nm");
            let stdout = String::from_utf8_lossy(&output.stdout);

            let mut stub_c = String::new();
            for line in stdout.lines() {
                if let Some(sym) = line.split_whitespace().next() {
                    if sym
                        .chars()
                        .all(|c| c.is_ascii_alphanumeric() || c == '_')
                        && !sym.starts_with('_')
                    {
                        stub_c.push_str(&format!("void {sym}(void) {{}}\n"));
                    }
                }
            }

            let c_path = format!("{out_dir}/app_syms.c");
            let so_path = format!("{out_dir}/libapp_syms.so");
            std::fs::write(&c_path, stub_c).unwrap();
            std::process::Command::new("cc")
                .args(["-shared", "-fPIC", &c_path, "-o", &so_path])
                .status()
                .expect("failed to compile stub .so");

            println!("cargo:rustc-link-search=native={out_dir}");
            println!("cargo:rustc-link-lib=dylib=app_syms");
            println!("cargo:rustc-link-arg=-Wl,-rpath,{out_dir}");
        }
        println!("cargo:rustc-link-arg=-Wl,--allow-shlib-undefined");
    }
}
