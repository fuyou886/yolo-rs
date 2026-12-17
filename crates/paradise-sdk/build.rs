fn main() {
    println!("cargo:rerun-if-changed=lib/libparadise_api.a");

    let arch = std::env::var("CARGO_CFG_TARGET_ARCH").unwrap_or_default();
    let os = std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();

    // libparadise_api.a is an Android aarch64 static archive (C++ ABI member
    // functions exported as p_<hash> via asm labels, no C++ runtime deps).
    // Link it only for the real device target; other targets get the stub.
    if arch == "aarch64" && os == "android" {
        let dir = format!("{}/lib", env!("CARGO_MANIFEST_DIR"));
        println!("cargo:rustc-link-search=native={dir}");
        println!("cargo:rustc-link-lib=static=paradise_api");
    }
}