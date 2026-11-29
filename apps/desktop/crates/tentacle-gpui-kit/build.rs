//! Les icônes embarquées : chaque `assets/icons/<nom>.svg` devient une
//! variante de `shell::Icon` — AJOUTER UNE ICÔNE = POSER SON FICHIER.
//!
//! `heart-regular.svg` → `Icon::Heart` ; `heart-fill.svg` → `Icon::HeartFill` ;
//! `caret_down-bold.svg` → `Icon::CaretDownBold` (le suffixe `-regular` tombe,
//! `_` et `-` séparent les mots). Sans dépendance : ce script écrit la liste
//! dans `$OUT_DIR/icons.rs`, incluse par `src/shell/icons.rs`.

use std::fmt::Write as _;
use std::path::Path;

fn variant_of(stem: &str) -> String {
    let stem = stem.strip_suffix("-regular").unwrap_or(stem);
    stem.split(['-', '_'])
        .filter(|word| !word.is_empty())
        .map(|word| {
            let mut chars = word.chars();
            let first = chars.next().unwrap().to_ascii_uppercase();
            format!("{first}{}", chars.as_str())
        })
        .collect()
}

fn main() {
    let dir = Path::new("assets/icons");
    println!("cargo:rerun-if-changed=assets/icons");
    let mut stems: Vec<String> = std::fs::read_dir(dir)
        .expect("assets/icons")
        .filter_map(|entry| {
            let path = entry.ok()?.path();
            (path.extension()? == "svg").then(|| path.file_stem()?.to_str().map(str::to_string))?
        })
        .collect();
    stems.sort();

    // Écrit dans un littéral Rust : sous Windows, les `\` du chemin y seraient des échappements
    // (« unknown character escape ») — les `/` valent aussi pour `include_bytes!` sous Windows.
    let root = std::env::var("CARGO_MANIFEST_DIR").unwrap().replace('\\', "/");
    let mut out = String::new();
    out.push_str("/// Les icônes embarquées (une par fichier de `assets/icons/`).\n");
    out.push_str("#[derive(Clone, Copy, Debug, PartialEq, Eq)]\npub enum Icon {\n");
    for stem in &stems {
        writeln!(out, "    {},", variant_of(stem)).unwrap();
    }
    out.push_str("}\n\nimpl Icon {\n    /// Le chemin de l'actif (`svg().path(…)`).\n");
    out.push_str("    pub fn path(self) -> &'static str {\n        match self {\n");
    for stem in &stems {
        writeln!(out, "            Icon::{} => \"icons/{stem}.svg\",", variant_of(stem)).unwrap();
    }
    out.push_str("        }\n    }\n}\n\n");
    out.push_str("const ASSETS: &[(&str, &[u8])] = &[\n");
    for stem in &stems {
        writeln!(
            out,
            "    (\"icons/{stem}.svg\", include_bytes!(\"{root}/assets/icons/{stem}.svg\")),"
        )
        .unwrap();
    }
    out.push_str("];\n");
    let target = Path::new(&std::env::var("OUT_DIR").unwrap()).join("icons.rs");
    std::fs::write(target, out).unwrap();
}
