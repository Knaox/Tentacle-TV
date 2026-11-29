//! La table des drapeaux (`assets/flags/<CODE>.svg`, `country-flag-icons` 3:2, MIT) : un `match`
//! code pays → octets du SVG, écrit dans `OUT_DIR/flags.rs` (inclus par `metadata/flags.rs`).
use std::{env, fs, path::Path};

fn main() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/flags");
    println!("cargo:rerun-if-changed={}", dir.display());
    let mut codes: Vec<String> = fs::read_dir(&dir)
        .expect("assets/flags")
        .filter_map(|entry| {
            let name = entry.ok()?.file_name().into_string().ok()?;
            let code = name.strip_suffix(".svg")?;
            (code.len() == 2 && code.chars().all(|c| c.is_ascii_uppercase())).then(|| code.to_owned())
        })
        .collect();
    codes.sort();
    let mut out = String::from(
        "/// Le SVG du drapeau d'un pays (code ISO en capitales).\npub fn flag_svg(code: &str) -> Option<&'static [u8]> {\n    Some(match code {\n",
    );
    for code in &codes {
        let file = dir.join(format!("{code}.svg"));
        out.push_str(&format!(
            "        \"{code}\" => include_bytes!({:?}),\n",
            file.display().to_string()
        ));
    }
    out.push_str("        _ => return None,\n    })\n}\n");
    fs::write(Path::new(&env::var("OUT_DIR").expect("OUT_DIR")).join("flags.rs"), out).expect("flags.rs");
}
