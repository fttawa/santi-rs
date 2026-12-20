//! Slow end-to-end check. Treat every exported snippet exactly like a user's file.
use santi_rs::{SCENES, Scene};
use std::fs;
use std::path::Path;
use std::process::Command;

fn check_program(folder: &Path, scene: &Scene, alt: bool) {
    let name = format!(
        "v{}_s{}_{}",
        scene.volume,
        scene.number,
        if alt { "b" } else { "a" }
    );
    let path = folder.join(format!("{name}.rs"));
    let exe = folder.join(format!("{name}{}", std::env::consts::EXE_SUFFIX));
    fs::write(&path, scene.program(alt)).unwrap();
    let output = Command::new("rustc")
        .env("TMP", folder)
        .env("TEMP", folder)
        .env("TMPDIR", folder)
        .args(["--edition=2024", "-Dwarnings", "-Cstrip=symbols"])
        .arg(&path)
        .arg("-o")
        .arg(&exe)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{name}\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let output = Command::new(&exe).output().unwrap();
    assert!(
        output.status.success(),
        "{name}\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        String::from_utf8(output.stdout)
            .unwrap()
            .replace("\r\n", "\n"),
        format!("{}\n", scene.read(alt)),
        "{name}"
    );
    let symbols = exe.with_extension("pdb");
    if symbols.is_file() {
        fs::remove_file(symbols).unwrap();
    }
    fs::remove_file(exe).unwrap();
    fs::remove_file(path).unwrap();
}

#[test]
#[ignore = "compiles and executes every exported program in isolation"]
fn run_every_independent_program() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("target")
        .join(format!("snippets-{}", std::process::id()));
    fs::create_dir_all(&folder).unwrap();
    let mut count = 0;
    for scene in SCENES {
        check_program(&folder, scene, false);
        count += 1;
        if scene.branch.is_some() {
            check_program(&folder, scene, true);
            count += 1;
        }
        if scene.number == 36 {
            eprintln!("《{}》复核通过，累计 {count} 份。", scene.book());
        }
    }
    assert_eq!(count, 151);
    fs::remove_dir(folder).unwrap();
}
