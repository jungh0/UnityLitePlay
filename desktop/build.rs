fn main() {
    println!("cargo:rerun-if-env-changed=LITEPLAY_GIT_URL");
    println!("cargo:rerun-if-changed=UI");
    if std::env::var("CARGO_CFG_TARGET_OS").unwrap() == "windows" {
        println!("cargo:rerun-if-changed=../native/Display.cpp");
        cc::Build::new()
            .cpp(true)
            .flag("/std:c++17")
            .flag("/EHsc")
            .file("../native/Display.cpp")
            .compile("display");
        for lib in ["d3d11", "dcomp", "dxgi"] {
            println!("cargo:rustc-link-lib={lib}");
        }
    }
    tauri_build::build()
}
