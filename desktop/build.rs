//! Attaches the icon to vilex.exe: windres with the GNU toolchain, rc.exe from the Windows SDK with MSVC.
//! Without an icon the Windows 11 taskbar shows the default window image, even when the window has its own icon.
//! A computer without either tool can still build, only the icon is missing, with a warning.
use std::{env::var, path::PathBuf, process::Command};
fn main() {
    println!("cargo:rerun-if-changed=ui/vilex.ico");
    println!("cargo:rerun-if-changed=ui/vilex.rc");
    if var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let dir = var("OUT_DIR").unwrap();
    // The text service for VS Code, built from the folder tsf before this. Without it that item is not in the menu
    println!("cargo:rerun-if-env-changed=VILEX_TSF");
    let service = var("VILEX_TSF").map(|path| {
        println!("cargo:rerun-if-changed={path}");
        std::fs::read(path).expect("VILEX_TSF")
    });
    std::fs::write(format!("{dir}/vilex_tsf.dll"), service.unwrap_or_default()).unwrap();
    let ok = |c: &mut Command| c.status().is_ok_and(|s| s.success());
    if var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("gnu") {
        let out = format!("{dir}/icon.o");
        if ["x86_64-w64-mingw32-windres", "windres"]
            .iter()
            .any(|w| ok(Command::new(w).args(["ui/vilex.rc", "-O", "coff", "-o", &out])))
        {
            println!("cargo:rustc-link-arg-bins={out}");
            return;
        }
    } else {
        let out = format!("{dir}/vilex.res");
        if rc()
            .into_iter()
            .any(|rc| ok(Command::new(rc).args(["/nologo", "/fo", &out, "ui/vilex.rc"])))
        {
            println!("cargo:rustc-link-arg-bins={out}");
            return;
        }
    }
    println!("cargo:warning=không tìm thấy windres hay rc.exe, vilex.exe sẽ không có biểu tượng");
}

/// rc.exe in PATH, then the newest one in the Windows SDK for the architecture of this computer
fn rc() -> Vec<PathBuf> {
    let mut v = vec![PathBuf::from("rc.exe")];
    let arch = match var("HOST").unwrap_or_default().split('-').next() {
        Some("aarch64") => "arm64",
        Some("i686") => "x86",
        _ => "x64",
    };
    let kits = PathBuf::from(var("ProgramFiles(x86)").unwrap_or(r"C:\Program Files (x86)".into()))
        .join(r"Windows Kits\10\bin");
    let mut found: Vec<PathBuf> = std::fs::read_dir(&kits)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path().join(arch).join("rc.exe"))
        .filter(|p| p.exists())
        .collect();
    found.sort_by_key(|p| {
        std::cmp::Reverse(
            p.parent()
                .and_then(|p| p.parent())
                .and_then(|p| p.file_name())
                .map(|n| {
                    n.to_string_lossy()
                        .split('.')
                        .map(|x| x.parse::<u32>().unwrap_or(0))
                        .collect::<Vec<_>>()
                }),
        )
    });
    v.extend(found);
    v
}
