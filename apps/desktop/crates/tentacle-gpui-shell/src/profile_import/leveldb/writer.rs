//! Un ÉCRIVAIN LevelDB minimal, pour les ESSAIS seulement : il fabrique des bases au format exact
//! (journal découpé en blocs, lots, tables sans compression, MANIFEST) afin de prouver le lecteur
//! et l'import sans dépendre d'un Chromium. Les tables compressées (Snappy) se prouvent sur la
//! copie d'un vrai profil (`profile_import/probe.rs`).

use std::path::Path;

use super::format::Pair;

/// Une entrée de table : la clé, sa séquence, sa valeur (`None` : un effacement).
pub type TableEntry<'a> = (&'a [u8], u64, Option<&'a [u8]>);

pub fn varint(mut value: u64, out: &mut Vec<u8>) {
    while value >= 0x80 {
        out.push((value as u8) | 0x80);
        value >>= 7;
    }
    out.push(value as u8);
}

fn slice(bytes: &[u8], out: &mut Vec<u8>) {
    varint(bytes.len() as u64, out);
    out.extend_from_slice(bytes);
}

/// Un lot du journal : `(clé, Some(valeur))` met, `(clé, None)` efface.
pub fn batch(sequence: u64, writes: &[(&[u8], Option<&[u8]>)]) -> Vec<u8> {
    let mut out = sequence.to_le_bytes().to_vec();
    out.extend_from_slice(&(writes.len() as u32).to_le_bytes());
    for (key, value) in writes {
        out.push(u8::from(value.is_some()));
        slice(key, &mut out);
        if let Some(value) = value {
            slice(value, &mut out);
        }
    }
    out
}

/// Un fichier au format du journal : chaque enregistrement découpé aux frontières de 32 Kio.
pub fn log_file(records: &[Vec<u8>]) -> Vec<u8> {
    const BLOCK: usize = 32 * 1024;
    let mut out = Vec::new();
    for record in records {
        let mut rest: &[u8] = record;
        let mut first = true;
        loop {
            let left = BLOCK - out.len() % BLOCK;
            if left < 7 {
                out.resize(out.len() + left, 0);
                continue;
            }
            let room = left - 7;
            let take = rest.len().min(room);
            let last = take == rest.len();
            let kind = match (first, last) {
                (true, true) => 1,
                (true, false) => 2,
                (false, false) => 3,
                (false, true) => 4,
            };
            out.extend_from_slice(&[0, 0, 0, 0]);
            out.extend_from_slice(&(take as u16).to_le_bytes());
            out.push(kind);
            out.extend_from_slice(&rest[..take]);
            rest = &rest[take..];
            first = false;
            if last {
                break;
            }
        }
    }
    out
}

/// Un bloc (préfixes partagés, un seul redémarrage).
pub fn block(entries: &[Pair]) -> Vec<u8> {
    let (mut out, mut previous) = (Vec::new(), Vec::<u8>::new());
    for (key, value) in entries {
        let shared = previous.iter().zip(key).take_while(|(a, b)| a == b).count();
        varint(shared as u64, &mut out);
        varint((key.len() - shared) as u64, &mut out);
        varint(value.len() as u64, &mut out);
        out.extend_from_slice(&key[shared..]);
        out.extend_from_slice(value);
        previous.clone_from(key);
    }
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&1u32.to_le_bytes());
    out
}

/// Une table d'UN bloc de données, sans compression : `(clé, séquence, valeur)` triées.
pub fn table(entries: &[TableEntry]) -> Vec<u8> {
    let internal: Vec<Pair> = entries
        .iter()
        .map(|(key, sequence, value)| {
            let mut internal = key.to_vec();
            internal.extend_from_slice(&((sequence << 8) | u64::from(value.is_some())).to_le_bytes());
            (internal, value.unwrap_or_default().to_vec())
        })
        .collect();
    let mut file = block(&internal);
    let data_size = file.len() as u64;
    file.extend_from_slice(&[0, 0, 0, 0, 0]);
    let mut handle = Vec::new();
    varint(0, &mut handle);
    varint(data_size, &mut handle);
    let last_key = internal.last().map(|(key, _)| key.clone()).unwrap_or_default();
    let index_at = file.len() as u64;
    let index = block(&[(last_key, handle)]);
    let index_size = index.len() as u64;
    file.extend_from_slice(&index);
    file.extend_from_slice(&[0, 0, 0, 0, 0]);
    let mut footer = Vec::new();
    varint(index_at, &mut footer);
    varint(0, &mut footer);
    varint(index_at, &mut footer);
    varint(index_size, &mut footer);
    footer.resize(40, 0);
    footer.extend_from_slice(&0xdb47_7524_8b80_fb57u64.to_le_bytes());
    file.extend_from_slice(&footer);
    file
}

/// Une édition de version : numéro de journal, tables ajoutées (niveau 0), tables retirées.
pub fn version_edit(log_number: u64, added: &[u64], removed: &[u64]) -> Vec<u8> {
    let mut out = Vec::new();
    varint(1, &mut out);
    slice(b"leveldb.BytewiseComparator", &mut out);
    varint(2, &mut out);
    varint(log_number, &mut out);
    for number in removed {
        varint(6, &mut out);
        varint(0, &mut out);
        varint(*number, &mut out);
    }
    for number in added {
        varint(7, &mut out);
        varint(0, &mut out);
        varint(*number, &mut out);
        varint(100, &mut out);
        slice(b"a", &mut out);
        slice(b"z", &mut out);
    }
    out
}

/// Une base complète dans `dir` : le MANIFEST, `CURRENT`, des tables et un journal.
pub fn write_db(dir: &Path, edits: &[Vec<u8>], tables: &[(u64, Vec<u8>)], logs: &[(u64, Vec<Vec<u8>>)]) {
    std::fs::create_dir_all(dir).expect("dossier de la base");
    std::fs::write(dir.join("MANIFEST-000001"), log_file(edits)).expect("manifest");
    std::fs::write(dir.join("CURRENT"), "MANIFEST-000001\n").expect("current");
    for (number, bytes) in tables {
        std::fs::write(dir.join(format!("{number:06}.ldb")), bytes).expect("table");
    }
    for (number, batches) in logs {
        std::fs::write(dir.join(format!("{number:06}.log")), log_file(batches)).expect("journal");
    }
}
