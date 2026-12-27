// Para los build.rs de las apps: include!("../../recursos.rs");
use std::{env, fs, path::PathBuf, process::Command};

/// El icono (app.ico) y la versión que enseña el Explorador. Sin FileVersion, .NET y PowerShell dan por vacíos los demás textos.
fn recursos(nombre: &str, exe: &str) {
    let v = env::var("CARGO_PKG_VERSION").unwrap();
    let salida = PathBuf::from(env::var("OUT_DIR").unwrap());
    let rc = format!(
        r#"1 ICON "app.ico"
1 VERSIONINFO FILEVERSION {n},0 PRODUCTVERSION {n},0 FILEOS 0x40004 FILETYPE 1
BEGIN
  BLOCK "StringFileInfo" BEGIN BLOCK "040904B0" BEGIN
    VALUE "CompanyName", "coricogit"
    VALUE "FileDescription", "{nombre}"
    VALUE "FileVersion", "{v}"
    VALUE "ProductName", "{nombre}"
    VALUE "ProductVersion", "{v}"
    VALUE "OriginalFilename", "{exe}"
  END END
  BLOCK "VarFileInfo" BEGIN VALUE "Translation", 0x409, 1200 END
END
"#,
        n = v.replace('.', ",")
    );
    let (de, a) = (salida.join("app.rc"), salida.join("app.o"));
    fs::write(&de, rc).unwrap();
    let bien = Command::new("x86_64-w64-mingw32-windres").arg("-I.").arg(&de).arg(&a).status().expect("windres").success();
    assert!(bien, "windres no pudo con el icono");
    println!("cargo:rustc-link-arg-bins={}", a.display());
    println!("cargo:rerun-if-changed=app.ico");
    println!("cargo:rerun-if-changed=../../recursos.rs");
}
