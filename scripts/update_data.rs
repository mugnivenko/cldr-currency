#!/usr/bin/env -S cargo +nightly -Zscript
---
[package]
edition = "2024"

[dependencies]
ureq = "3"
---

use std::{error::Error, fs, path::{Path, PathBuf}};

const TAG: &str = "49.0.0";
const FILES: [(&str, &str); 2] = [
    (
        "cldr-core/supplemental/currencyData.json",
        "currencyData.json",
    ),
    (
        "cldr-numbers-full/main/en/currencies.json",
        "currencies.json",
    ),
];

fn main() -> Result<(), Box<dyn Error>> {
    let root: PathBuf = env!("CARGO_MANIFEST_DIR").into();

    let data = root.join("../data");
    if data.exists() {
        fs::remove_dir_all(&data)?;
    }
    fs::create_dir_all(&data)?;
    for (source, target) in FILES {
        download(source, &data.join(target))?;
    }
    Ok(())
}

fn download(source: &str, target: &Path) -> Result<(), Box<dyn Error>> {
    let url = format!(
        "https://raw.githubusercontent.com/unicode-org/cldr-json/{TAG}/cldr-json/{source}"
    );
    let body = ureq::get(&url).call()?.body_mut().read_to_vec()?;
    fs::write(target, body)?;
    Ok(())
}
