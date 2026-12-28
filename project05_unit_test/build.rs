use std::env;
use std::fs::File;
use std::io::Write;
use std::path::PathBuf;
use std::process::Command;

fn main() {
    let out = &PathBuf::from(env::var_os("OUT_DIR").unwrap());
    File::create(out.join("memory.x"))
        .unwrap()
        .write_all(include_bytes!("memory.x"))
        .unwrap();
    println!("cargo:rustc-link-search={}", out.display());
    println!("cargo:rerun-if-changed=memory.x");

    println!("cargo:rustc-link-arg-bins=--nmagic");
    println!("cargo:rustc-link-arg-bins=-Tlink.x");
    println!("cargo:rustc-link-arg-bins=-Tdefmt.x");

    // UF2ファイルを生成
    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let target_dir = manifest_dir.join("target/thumbv6m-none-eabi/debug");
    let elf_path = target_dir.join("project05_unit_test");
    let uf2_path = target_dir.join("project05_unit_test.uf2");
    
    if elf_path.exists() {
        let status = Command::new("elf2uf2-rs")
            .arg(&elf_path)
            .arg(&uf2_path)
            .status();
        
        match status {
            Ok(status) if status.success() => {
                println!("cargo:warning=Generated UF2: {}", uf2_path.display());
            }
            Err(_) => {
                println!("cargo:warning=elf2uf2-rs command not found");
            }
            Ok(_) => {
                println!("cargo:warning=UF2 generation failed");
            }
        }
    }
}
