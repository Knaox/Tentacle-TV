//! I-7 : le cache disque des images décodées — relu à l'identique, refusé s'il est abîmé, borné.
use super::{encode, prune};

fn parse(bytes: Vec<u8>) -> Option<image::RgbaImage> {
    super::parse(&bytes[..], bytes.len() as u64)
}

#[test]
fn une_image_relue_du_disque_est_identique() {
    let pixels: Vec<u8> = (0..3 * 2 * 4).map(|n| n as u8).collect();
    let image = parse(encode(3, 2, &pixels)).expect("relue");
    assert_eq!(image.dimensions(), (3, 2));
    assert_eq!(image.as_raw(), &pixels);
}

#[test]
fn un_fichier_tronque_ou_incoherent_est_refuse() {
    let pixels = vec![7u8; 3 * 2 * 4];
    let mut bytes = encode(3, 2, &pixels);
    bytes.pop();
    assert!(parse(bytes).is_none(), "tronqué");
    assert!(parse(encode(0, 2, &[])).is_none(), "vide");
    assert!(parse(vec![1, 2, 3]).is_none(), "sans en-tête");
}

#[test]
fn le_dossier_est_ramene_sous_son_budget_en_gardant_les_plus_recents() {
    let dir = std::env::temp_dir().join(format!("tentacle-spill-test-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("dossier");
    let now = std::time::SystemTime::now();
    for (index, age) in [(0u8, 30u64), (1, 20), (2, 10)] {
        let path = dir.join(format!("{index}.px"));
        std::fs::write(&path, vec![index; 100]).expect("écrit");
        let file = std::fs::File::options().append(true).open(&path).expect("ouvert");
        file.set_modified(now - std::time::Duration::from_secs(age))
            .expect("date");
    }
    prune(&dir, 250);
    let mut kept: Vec<String> = std::fs::read_dir(&dir)
        .expect("relu")
        .filter_map(Result::ok)
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .collect();
    kept.sort();
    assert_eq!(kept, ["1.px", "2.px"], "le plus ancien part");
    let _ = std::fs::remove_dir_all(&dir);
}
