// Copyright (c) 2026, Nathaniel T. Berry
// Licensed under the Apache License, Version 2.0.

//! Copy shared policy presets into OUT_DIR for the binary embed.
//!
//! Gitignored `*.tmp.yml` and `*.tmp.cedar` overlays stay on the
//! machine that wrote them. They are not compiled into a release.

use std::{
    env,
    fs,
    path::{
        Path,
        PathBuf,
    },
};

fn main() {
    let manifest = PathBuf::from(env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR"));
    let out = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR")).join("policies");
    let src = manifest.join("policies");
    println!("cargo:rerun-if-changed={}", src.display());
    let _ = fs::remove_dir_all(&out);
    copy_presets(&src, &out);
}

fn copy_presets(src: &Path, dest: &Path) {
    fs::create_dir_all(dest).unwrap_or_else(|err| panic!("create {}: {err}", dest.display()));
    let entries = fs::read_dir(src).unwrap_or_else(|err| panic!("read {}: {err}", src.display()));
    for entry in entries {
        let entry = entry.unwrap_or_else(|err| panic!("read entry in {}: {err}", src.display()));
        let name = entry.file_name();
        let label = name.to_string_lossy();
        if label.contains(".tmp.") || label.starts_with('.') {
            continue;
        }
        let from = entry.path();
        let to = dest.join(&name);
        if from.is_dir() {
            copy_presets(&from, &to);
        } else {
            fs::copy(&from, &to).unwrap_or_else(|err| panic!("copy {} to {}: {err}", from.display(), to.display()));
        }
    }
}
