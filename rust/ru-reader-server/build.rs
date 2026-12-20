use std::{env, fs, path::Path, process::Command};

fn main() {
    println!("cargo:rerun-if-changed=../../assets/icon.ico");
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let out = Path::new(&env::var("OUT_DIR").unwrap()).join("icon");
    fs::create_dir_all(&out).unwrap();
    fs::copy("../../assets/icon.ico", out.join("icon.ico")).unwrap();
    fs::write(out.join("icon.rc"), "1 ICON \"icon.ico\"\n").unwrap();
    let embedded = Command::new("windres")
        .arg("-i")
        .arg(out.join("icon.rc"))
        .arg("-o")
        .arg(out.join("icon.o"))
        .status()
        .map(|status| status.success())
        .unwrap_or(false);
    if embedded {
        println!("cargo:rustc-link-arg={}", out.join("icon.o").display());
    } else {
        println!("cargo:warning=windres not found: the icon is not embedded in ru-reader-server.exe");
    }
}
