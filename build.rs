use std::env;
use std::fs;
use std::path::Path;

use cmake::Config;

fn main() {
    unsafe {
        env::set_var("CMAKE_POLICY_VERSION_MINIMUM", "3.5");
    }

    let dst = Config::new("cxx")
        .define("CMAKE_BUILD_TYPE", "Release")
        .define("CMAKE_POLICY_VERSION_MINIMUM", "3.5")
        .define("RETDEC_ENABLE_ALL", "OFF")
        .define("RETDEC_TESTS", "OFF")
        .define("RETDEC_DOC", "OFF")
        .define("RETDEC_DEV_TOOLS", "OFF")
        .define("RETDEC_ENABLE_RETDEC", "ON")
        .define("RETDEC_ENABLE_BIN2LLVMIR", "ON")
        .define("RETDEC_ENABLE_LLVMIR2HLL", "ON")
        .build();

    let install_lib = dst.join("lib");
    let install_include = dst.join("include");
    let install_share = dst.join("share").join("retdec");
    let install_support = install_share.join("support");
    let install_config = install_share.join("decompiler-config.json");

    println!(
        "cargo:rustc-env=RETDECR_SUPPORT_DIR={}",
        install_support.display()
    );
    println!(
        "cargo:rustc-env=RETDECR_DEFAULT_CONFIG={}",
        install_config.display()
    );

    if !install_include.is_dir() {
        panic!(
            "cmake install include directory {} does not exist",
            install_include.display(),
        );
    }

    println!("cargo:rustc-link-search=native={}", install_lib.display());

    let entries = fs::read_dir(&install_lib).unwrap();
    for entry in entries {
        let entry = entry.unwrap();
        let path = entry.path();
        if let Some(name) = static_archive_link_name(&path) {
            println!("cargo:rustc-link-lib=static:-bundle,+whole-archive={name}");
        }
    }

    link_system_libraries();

    let install_include_retdec = install_include.join("retdec");

    cxx_build::bridge("src/bridge.rs")
        .file("cxx/retdec_bridge.cc")
        .include("cxx")
        .include(&install_include)
        .include(&install_include_retdec)
        .std("c++17")
        .warnings(false)
        .compile("retdec_bridge_rust");

    println!("cargo:rerun-if-changed=src/bridge.rs");
    println!("cargo:rerun-if-changed=cxx/retdec_bridge.h");
    println!("cargo:rerun-if-changed=cxx/retdec_bridge.cc");
    println!("cargo:rerun-if-changed=cxx/CMakeLists.txt");
}

fn static_archive_link_name(path: &Path) -> Option<String> {
    if !matches!(path.extension().and_then(|e| e.to_str()), Some("a" | "lib")) {
        return None;
    }
    let stem = path.file_stem().and_then(|s| s.to_str())?;
    let name = stem.strip_prefix("lib").unwrap_or(stem);
    Some(name.to_owned())
}

fn link_system_libraries() {
    println!("cargo:rustc-link-lib=dylib=z");

    let target_os = env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    match target_os.as_str() {
        "macos" => {
            println!("cargo:rustc-link-lib=dylib=c++");
            println!("cargo:rustc-link-lib=framework=CoreFoundation");
            println!("cargo:rustc-link-lib=framework=Security");
        }
        "linux" => {
            println!("cargo:rustc-link-lib=dylib=stdc++");
        }
        _ => {}
    }

    if let Ok(dir) = env::var("OPENSSL_LIB_DIR") {
        println!("cargo:rustc-link-search=native={dir}");
    }
    println!("cargo:rustc-link-lib=dylib=ssl");
    println!("cargo:rustc-link-lib=dylib=crypto");
}
