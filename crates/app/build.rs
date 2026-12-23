//! Icon, version and manifest of the executable.

use std::path::Path;

fn main() {
    println!("cargo:rerun-if-changed=assets/app.ico");
    println!("cargo:rerun-if-changed=app.manifest");
    let version = std::env::var("CARGO_PKG_VERSION").unwrap();
    let numbers = format!("{},0", version.replace('.', ","));
    // Forward slashes: a backslash starts an escape sequence in resource files.
    let here = std::env::var("CARGO_MANIFEST_DIR").unwrap().replace('\\', "/");
    let texts = [
        ("CompanyName", "Jornada 365"),
        ("FileDescription", "Atlas ScreenShot"),
        ("FileVersion", &version),
        ("InternalName", "AtlasScreenShot"),
        ("LegalCopyright", "MIT License"),
        ("OriginalFilename", "AtlasScreenShot.exe"),
        ("ProductName", "Atlas ScreenShot"),
        ("ProductVersion", &version),
    ];
    let texts: String = texts.iter().map(|(k, v)| format!("      VALUE \"{k}\", \"{v}\"\n")).collect();
    // 1 = first resource of its type; 24 = manifest; 0x40004 = Windows; 1 = application; 0x409, 1200 = Unicode.
    let rc = format!(
        "1 ICON \"{here}/assets/app.ico\"\n\
         1 24 \"{here}/app.manifest\"\n\
         1 VERSIONINFO\n\
         FILEVERSION {numbers}\n\
         PRODUCTVERSION {numbers}\n\
         FILEFLAGSMASK 0x3fL\n\
         FILEFLAGS 0x0L\n\
         FILEOS 0x40004L\n\
         FILETYPE 0x1L\n\
         FILESUBTYPE 0x0L\n\
         BEGIN\n  BLOCK \"StringFileInfo\"\n  BEGIN\n    BLOCK \"040904b0\"\n    BEGIN\n{texts}    END\n  END\n\
         BLOCK \"VarFileInfo\"\n  BEGIN\n    VALUE \"Translation\", 0x409, 1200\n  END\nEND\n"
    );
    let out = Path::new(&std::env::var("OUT_DIR").unwrap()).join("app.rc");
    std::fs::write(&out, rc).unwrap();
    embed_resource::compile(&out, embed_resource::NONE).manifest_required().unwrap();
    libraries_only_from_windows();
}

/// Windows looks for the libraries of a program first in its own folder, which for a portable copy is often the one of
/// the downloads. 0x800 = LOAD_LIBRARY_SEARCH_SYSTEM32: only in System32.
fn libraries_only_from_windows() {
    let var = |n: &str| std::env::var(n).unwrap_or_default();
    match (&*var("CARGO_CFG_TARGET_ENV"), &*var("CARGO_CFG_TARGET_ABI")) {
        ("msvc", _) => println!("cargo:rustc-link-arg-bins=/DEPENDENTLOADFLAG:0x800"),
        ("gnu", "llvm") => println!("cargo:rustc-link-arg-bins=-Wl,-Xlink=-dependentloadflag:0x800"),
        _ => println!("cargo:warning=this linker does not limit where the libraries come from"),
    }
}
