//! Le FORMAT de LevelDB, en lecture : nombres variables, blocs, tables (`.ldb`), journal
//! (`.log`, et le MANIFEST, qui en a la forme), lots d'écritures et éditions de version.
//! Référence : `doc/table_format.md`, `doc/log_format.md` et `db/version_edit.cc` de LevelDB.
//!
//! Tout est vérifié par bornes : une base abîmée donne `Corrupt`, jamais une panique.

use super::snappy;

/// Une donnée abîmée (ce qui l'a trahie : pour le journal du développeur, jamais une valeur).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Corrupt(pub &'static str);

/// Une entrée datée : la clé de l'utilisateur, son numéro de séquence, sa valeur (`None` :
/// effacée à cette séquence).
pub type Entry = (Vec<u8>, u64, Option<Vec<u8>>);
/// Une paire d'un bloc : sa clé (préfixe rebâti), sa valeur.
pub type Pair = (Vec<u8>, Vec<u8>);

pub fn varint64(bytes: &[u8], mut at: usize) -> Result<(u64, usize), Corrupt> {
    let mut value = 0u64;
    for shift in (0..64).step_by(7) {
        let byte = *bytes.get(at).ok_or(Corrupt("nombre variable tronqué"))?;
        at += 1;
        value |= u64::from(byte & 0x7F) << shift;
        if byte < 0x80 {
            return Ok((value, at));
        }
    }
    Err(Corrupt("nombre variable trop long"))
}

fn varint_usize(bytes: &[u8], at: usize) -> Result<(usize, usize), Corrupt> {
    let (value, at) = varint64(bytes, at)?;
    usize::try_from(value)
        .map(|value| (value, at))
        .map_err(|_| Corrupt("longueur démesurée"))
}

/// Une tranche préfixée de sa longueur (`varstring`).
fn slice(bytes: &[u8], at: usize) -> Result<(&[u8], usize), Corrupt> {
    let (length, at) = varint_usize(bytes, at)?;
    let end = at.checked_add(length).ok_or(Corrupt("longueur démesurée"))?;
    Ok((bytes.get(at..end).ok_or(Corrupt("tranche tronquée"))?, end))
}

/// Les paires d'un bloc (clés à préfixe partagé) ; le tableau des redémarrages est ignoré.
pub fn block_entries(block: &[u8]) -> Result<Vec<Pair>, Corrupt> {
    let count_at = block.len().checked_sub(4).ok_or(Corrupt("bloc trop court"))?;
    let restarts = u32::from_le_bytes(block[count_at..].try_into().map_err(|_| Corrupt("bloc"))?) as usize;
    let end = restarts
        .checked_mul(4)
        .and_then(|bytes| count_at.checked_sub(bytes))
        .ok_or(Corrupt("redémarrages hors du bloc"))?;
    let (mut at, mut key, mut out) = (0, Vec::new(), Vec::new());
    while at < end {
        let (shared, next) = varint_usize(block, at)?;
        let (own, next) = varint_usize(block, next)?;
        let (value_length, next) = varint_usize(block, next)?;
        if shared > key.len() {
            return Err(Corrupt("préfixe partagé plus long que la clé"));
        }
        let own_end = next.checked_add(own).ok_or(Corrupt("clé démesurée"))?;
        let value_end = own_end.checked_add(value_length).ok_or(Corrupt("valeur démesurée"))?;
        if value_end > end {
            return Err(Corrupt("entrée hors du bloc"));
        }
        key.truncate(shared);
        key.extend_from_slice(&block[next..own_end]);
        out.push((key.clone(), block[own_end..value_end].to_vec()));
        at = value_end;
    }
    Ok(out)
}

/// Le bloc désigné par une poignée (décalage, taille), décompressé selon son octet de type.
fn read_block(file: &[u8], handle: &[u8]) -> Result<Vec<u8>, Corrupt> {
    let (offset, at) = varint_usize(handle, 0)?;
    let (size, _) = varint_usize(handle, at)?;
    let end = offset.checked_add(size).ok_or(Corrupt("poignée démesurée"))?;
    let raw = file.get(offset..end).ok_or(Corrupt("bloc hors du fichier"))?;
    match file.get(end) {
        Some(0) => Ok(raw.to_vec()),
        Some(1) => snappy::decompress(raw),
        Some(_) => Err(Corrupt("compression inconnue")),
        None => Err(Corrupt("bloc sans en-queue")),
    }
}

const TABLE_MAGIC: u64 = 0xdb47_7524_8b80_fb57;

/// Les entrées d'une table (`.ldb`, `.sst`) : l'index mène aux blocs de données.
pub fn table_entries(file: &[u8]) -> Result<Vec<Entry>, Corrupt> {
    let footer_at = file.len().checked_sub(48).ok_or(Corrupt("table trop courte"))?;
    let footer = &file[footer_at..];
    let magic = u64::from_le_bytes(footer[40..48].try_into().map_err(|_| Corrupt("table"))?);
    if magic != TABLE_MAGIC {
        return Err(Corrupt("ce n'est pas une table LevelDB"));
    }
    // La poignée du méta-index d'abord (ignorée), puis celle de l'index.
    let (_, at) = varint64(footer, 0)?;
    let (_, at) = varint64(footer, at)?;
    let index = read_block(file, &footer[at..40])?;
    let mut out = Vec::new();
    for (_, handle) in block_entries(&index)? {
        for (internal, value) in block_entries(&read_block(file, &handle)?)? {
            let key_end = internal
                .len()
                .checked_sub(8)
                .ok_or(Corrupt("clé interne trop courte"))?;
            let tag = u64::from_le_bytes(internal[key_end..].try_into().map_err(|_| Corrupt("clé"))?);
            let value = match tag & 0xFF {
                1 => Some(value),
                0 => None,
                _ => return Err(Corrupt("type d'entrée inconnu")),
            };
            out.push((internal[..key_end].to_vec(), tag >> 8, value));
        }
    }
    Ok(out)
}

const LOG_BLOCK: usize = 32 * 1024;
const LOG_HEADER: usize = 7;

/// Les enregistrements d'un fichier au format du journal (le `.log`, le MANIFEST). Une fin
/// tronquée (l'app coupée en pleine écriture) arrête la lecture sans erreur : LevelDB fait de même.
pub fn log_records(file: &[u8]) -> Vec<Vec<u8>> {
    let (mut at, mut pending, mut out) = (0, Vec::new(), Vec::new());
    while at + LOG_HEADER <= file.len() {
        let left_in_block = LOG_BLOCK - at % LOG_BLOCK;
        if left_in_block < LOG_HEADER {
            at += left_in_block;
            continue;
        }
        let length = usize::from(u16::from_le_bytes([file[at + 4], file[at + 5]]));
        let kind = file[at + 6];
        let start = at + LOG_HEADER;
        let Some(payload) = file.get(start..start + length) else {
            break;
        };
        match kind {
            1 => out.push(payload.to_vec()),
            2 => pending = payload.to_vec(),
            3 => pending.extend_from_slice(payload),
            4 => {
                pending.extend_from_slice(payload);
                out.push(std::mem::take(&mut pending));
            }
            // 0 (ou inconnu) : le remplissage d'une fin de bloc — la suite est au bloc suivant.
            _ => {
                at = (at / LOG_BLOCK + 1) * LOG_BLOCK;
                continue;
            }
        }
        at = start + length;
    }
    out
}

/// Les écritures d'un lot du journal : séquence de départ, nombre, puis mises et effacements.
pub fn batch_entries(record: &[u8]) -> Result<Vec<Entry>, Corrupt> {
    let head = record.get(..12).ok_or(Corrupt("lot trop court"))?;
    let sequence = u64::from_le_bytes(head[..8].try_into().map_err(|_| Corrupt("lot"))?);
    let count = u32::from_le_bytes(head[8..12].try_into().map_err(|_| Corrupt("lot"))?);
    let (mut at, mut out) = (12, Vec::new());
    for index in 0..u64::from(count) {
        let kind = *record.get(at).ok_or(Corrupt("lot tronqué"))?;
        let (key, next) = slice(record, at + 1)?;
        let (value, next) = match kind {
            1 => {
                let (value, next) = slice(record, next)?;
                (Some(value.to_vec()), next)
            }
            0 => (None, next),
            _ => return Err(Corrupt("écriture inconnue dans un lot")),
        };
        out.push((key.to_vec(), sequence + index, value));
        at = next;
    }
    Ok(out)
}

/// Ce que le MANIFEST dit des fichiers vivants.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Manifest {
    pub tables: std::collections::BTreeSet<u64>,
    pub log_number: u64,
    pub prev_log_number: u64,
}

/// Rejoue les éditions de version : fichiers ajoutés moins fichiers retirés.
pub fn manifest(records: &[Vec<u8>]) -> Result<Manifest, Corrupt> {
    let (mut manifest, mut removed) = (Manifest::default(), std::collections::BTreeSet::new());
    for record in records {
        let mut at = 0;
        while at < record.len() {
            let (tag, next) = varint64(record, at)?;
            at = match tag {
                1 => slice(record, next)?.1,
                2 => {
                    let (value, next) = varint64(record, next)?;
                    manifest.log_number = value;
                    next
                }
                9 => {
                    let (value, next) = varint64(record, next)?;
                    manifest.prev_log_number = value;
                    next
                }
                3 | 4 => varint64(record, next)?.1,
                5 => slice(record, varint64(record, next)?.1)?.1,
                6 => {
                    let (number, next) = varint64(record, varint64(record, next)?.1)?;
                    removed.insert(number);
                    next
                }
                7 => {
                    let (number, next) = varint64(record, varint64(record, next)?.1)?;
                    manifest.tables.insert(number);
                    let next = varint64(record, next)?.1;
                    slice(record, slice(record, next)?.1)?.1
                }
                _ => return Err(Corrupt("édition de version inconnue")),
            };
        }
    }
    manifest.tables.retain(|number| !removed.contains(number));
    Ok(manifest)
}
