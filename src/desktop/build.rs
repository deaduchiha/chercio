#![forbid(unsafe_code)]

use std::{
    env, fs,
    path::{Path, PathBuf},
    process::Command,
};

fn parse_ver_comma(raw: &str) -> String {
    let clean = raw.trim().trim_start_matches('v');
    let core = clean.split('-').next().unwrap_or(clean);
    let mut parts = [0u32; 4];
    for (idx, seg) in core.split('.').take(3).enumerate() {
        parts[idx] = seg.parse::<u32>().unwrap_or(0);
    }
    format!("{},{},{},{}", parts[0], parts[1], parts[2], parts[3])
}

fn which_exe(names: &[&str]) -> Option<PathBuf> {
    let path_var = env::var_os("PATH")?;
    for dir in env::split_paths(&path_var) {
        for name in names {
            let candidate = dir.join(name);
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }
    None
}

fn find_windows_kits_rc() -> Option<PathBuf> {
    let base = Path::new(r"C:\Program Files (x86)\Windows Kits\10\bin");
    let entries = fs::read_dir(base).ok()?;
    let mut versions: Vec<(String, PathBuf)> = Vec::new();
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        let candidate = entry.path().join("x64").join("rc.exe");
        if candidate.is_file() {
            versions.push((name, candidate));
        }
    }
    versions.sort_by(|a, b| a.0.cmp(&b.0));
    versions.pop().map(|(_, p)| p)
}

fn find_rc_compiler() -> Option<(&'static str, PathBuf)> {
    if let Some(p) = which_exe(&["rc.exe"]) {
        return Some(("rc", p));
    }
    if let Some(p) = find_windows_kits_rc() {
        return Some(("rc", p));
    }
    if let Some(p) = which_exe(&["llvm-rc.exe", "llvm-rc"]) {
        return Some(("llvm-rc", p));
    }
    if let Some(p) = which_exe(&["windres.exe", "windres", "x86_64-w64-mingw32-windres"]) {
        return Some(("windres", p));
    }
    None
}

fn fail_or_warn(required: bool, msg: &str) {
    if required {
        panic!("{msg}");
    }
    println!("cargo:warning={msg}");
}

fn main() {
    println!("cargo:rerun-if-changed=../../packaging/windows/chercio.rc");
    println!("cargo:rerun-if-changed=../../assets/brand/desktop/chercio.ico");
    println!("cargo:rerun-if-env-changed=CHERCIO_REQUIRE_WIN_ICON");
    println!("cargo:rerun-if-env-changed=CHERCIO_VERSION");

    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }

    let required = env::var("CHERCIO_REQUIRE_WIN_ICON").as_deref() == Ok("1");
    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR"));
    let out_dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR"));
    let rc_template = manifest_dir.join("../../packaging/windows/chercio.rc");
    let icon_path = manifest_dir.join("../../assets/brand/desktop/chercio.ico");

    if !icon_path.is_file() {
        fail_or_warn(
            required,
            &format!("Missing Windows icon asset: {}", icon_path.display()),
        );
        return;
    }

    let icon_abs = fs::canonicalize(&icon_path).unwrap_or(icon_path);
    let mut icon_str = icon_abs.to_string_lossy().replace('\\', "/");
    if let Some(stripped) = icon_str.strip_prefix("//?/") {
        icon_str = stripped.to_owned();
    }

    let ver_str = env::var("CHERCIO_VERSION")
        .ok()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| env::var("CARGO_PKG_VERSION").unwrap_or_else(|_| "0.3.1".to_owned()));
    let ver_str = ver_str.trim().trim_start_matches('v').to_owned();
    let ver_comma = parse_ver_comma(&ver_str);

    let Ok(template) = fs::read_to_string(&rc_template) else {
        fail_or_warn(
            required,
            &format!(
                "Could not read Windows rc template: {}",
                rc_template.display()
            ),
        );
        return;
    };

    let rendered = template
        .replace("__ICON_PATH__", &icon_str)
        .replace("__VER_COMMA__", &ver_comma)
        .replace("__VER_STR__", &ver_str);

    let rc_out = out_dir.join("chercio.rc");
    if let Err(err) = fs::write(&rc_out, rendered) {
        fail_or_warn(
            required,
            &format!("Failed writing generated rc file: {err}"),
        );
        return;
    }

    let Some((kind, tool)) = find_rc_compiler() else {
        fail_or_warn(
            required,
            "No Windows resource compiler (rc.exe, llvm-rc, or windres) found to embed Chercio.ico",
        );
        return;
    };

    let res_out = out_dir.join(if kind == "windres" {
        "chercio.o"
    } else {
        "chercio.res"
    });

    let mut cmd = Command::new(&tool);
    match kind {
        "rc" => {
            cmd.arg("/nologo").arg("/fo").arg(&res_out).arg(&rc_out);
        }
        "llvm-rc" => {
            cmd.arg("/fo").arg(&res_out).arg("--").arg(&rc_out);
        }
        "windres" => {
            cmd.arg("-i")
                .arg(&rc_out)
                .arg("-O")
                .arg("coff")
                .arg("-o")
                .arg(&res_out);
        }
        _ => unreachable!(),
    }

    match cmd.status() {
        Ok(status) if status.success() && res_out.is_file() => {
            println!("cargo:rustc-link-arg-bin=chercio={}", res_out.display());
        }
        Ok(status) => {
            fail_or_warn(
                required,
                &format!(
                    "Resource compiler {} exited with status {status}",
                    tool.display()
                ),
            );
        }
        Err(err) => {
            fail_or_warn(
                required,
                &format!("Failed to invoke {}: {err}", tool.display()),
            );
        }
    }
}
