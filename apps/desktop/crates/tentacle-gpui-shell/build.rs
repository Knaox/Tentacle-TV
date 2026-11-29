//! La version du bureau, lue dans `versions.json` (racine) : la SEULE source des versions.

fn main() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../../versions.json");
    println!("cargo:rerun-if-changed={path}");
    let text = std::fs::read_to_string(path).unwrap_or_default();
    // `"desktop": "1.50.0"` — lu à la main : aucune dépendance de construction.
    let version = text
        .split("\"desktop\"")
        .nth(1)
        .and_then(|rest| rest.split('"').nth(1))
        .filter(|v| !v.is_empty() && v.bytes().all(|b| b.is_ascii_digit() || b == b'.'))
        .unwrap_or("0.0.0");
    println!("cargo:rustc-env=TENTACLE_DESKTOP_VERSION={version}");
}
