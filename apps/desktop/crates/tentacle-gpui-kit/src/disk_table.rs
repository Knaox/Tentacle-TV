//! UNE PETITE TABLE sur le disque : une empreinte (8 octets) → une fiche de `N` octets, dans un seul
//! fichier relu au lancement. Pour ce qui se tire d'une image une fois et sert à chaque affichage :
//! la peau d'un film (`theme::extract`), la matière de son ruban (`ribbon`).
//!
//! - Jamais une adresse (elle porte un hôte, parfois un jeton) : son EMPREINTE.
//! - Borné : au-delà de `kept`, la moitié la plus ancienne part. Rien de plus qu'un cache : abîmé ou
//!   d'une autre version (`header`), il repart vide.
//! - `put` écrit sur le disque : jamais sur le fil de l'interface.
use std::collections::HashMap;
use std::fs;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock, PoisonError};

pub(crate) struct Table<const N: usize> {
    /// À changer avec la règle qui remplit les fiches : celles d'avant sont oubliées.
    header: &'static [u8; 4],
    kept: usize,
    file: OnceLock<PathBuf>,
    rows: Mutex<Option<Rows<N>>>,
}

struct Rows<const N: usize> {
    map: HashMap<u64, [u8; N]>,
    /// L'ordre d'arrivée, pour oublier les plus anciennes.
    order: Vec<u64>,
}

impl<const N: usize> Default for Rows<N> {
    fn default() -> Self {
        Self {
            map: HashMap::new(),
            order: Vec::new(),
        }
    }
}

impl<const N: usize> Rows<N> {
    /// Le contenu du fichier. PUR : une fin tronquée est ignorée.
    fn read(bytes: &[u8], header: &[u8; 4]) -> Self {
        let mut rows = Self::default();
        let Some(body) = bytes.strip_prefix(header) else {
            return rows;
        };
        for chunk in body.chunks_exact(8 + N) {
            let (key, row) = chunk.split_at(8);
            if let (Ok(key), Ok(row)) = (key.try_into(), row.try_into()) {
                rows.insert(u64::from_le_bytes(key), row);
            }
        }
        rows
    }

    fn insert(&mut self, key: u64, row: [u8; N]) {
        if self.map.insert(key, row).is_none() {
            self.order.push(key);
        }
    }

    /// Trop plein : oublie la moitié la plus ancienne ; rend le fichier à réécrire.
    fn trim(&mut self, kept: usize, header: &[u8; 4]) -> Option<Vec<u8>> {
        if self.order.len() <= kept {
            return None;
        }
        for key in self.order.drain(..kept / 2) {
            self.map.remove(&key);
        }
        let mut out = header.to_vec();
        for key in &self.order {
            if let Some(row) = self.map.get(key) {
                out.extend_from_slice(&key.to_le_bytes());
                out.extend_from_slice(row);
            }
        }
        Some(out)
    }
}

impl<const N: usize> Table<N> {
    pub(crate) const fn new(header: &'static [u8; 4], kept: usize) -> Self {
        Self {
            header,
            kept,
            file: OnceLock::new(),
            rows: Mutex::new(None),
        }
    }

    fn with<R>(&self, run: impl FnOnce(&mut Rows<N>) -> R) -> R {
        let mut rows = self.rows.lock().unwrap_or_else(PoisonError::into_inner);
        run(rows.get_or_insert_default())
    }

    /// Pose le fichier (une fois, au lancement) et le relit hors du fil de l'interface.
    pub(crate) fn set_file(&'static self, path: PathBuf) {
        if self.file.set(path.clone()).is_err() {
            return;
        }
        std::thread::spawn(move || {
            let bytes = fs::read(&path).unwrap_or_default();
            let mut on_disk = Rows::read(&bytes, self.header);
            self.with(|rows| {
                // Ce qui est arrivé pendant la lecture l'emporte.
                for key in std::mem::take(&mut rows.order) {
                    if let Some(row) = rows.map.get(&key) {
                        on_disk.insert(key, *row);
                    }
                }
                *rows = on_disk;
            });
        });
    }

    pub(crate) fn get(&self, key: u64) -> Option<[u8; N]> {
        self.with(|rows| rows.map.get(&key).copied())
    }

    /// Les `count` dernières fiches arrivées, la plus récente d'abord ; ce qui est relu à cet instant.
    pub(crate) fn latest(&self, count: usize) -> Vec<[u8; N]> {
        self.with(|rows| {
            let keys = rows.order.iter().rev().take(count);
            keys.filter_map(|key| rows.map.get(key).copied()).collect()
        })
    }

    pub(crate) fn contains(&self, key: u64) -> bool {
        self.with(|rows| rows.map.contains_key(&key))
    }

    pub(crate) fn put(&self, key: u64, row: [u8; N]) {
        let rewritten = self.with(|rows| {
            rows.insert(key, row);
            rows.trim(self.kept, self.header)
        });
        let Some(path) = self.file.get() else { return };
        let written = match rewritten {
            Some(bytes) => fs::write(path, bytes),
            None => append(path, self.header, &[&key.to_le_bytes()[..], &row[..]].concat()),
        };
        if let Err(error) = written {
            log::warn!("[table] cache non écrit : {}", error.kind());
        }
    }
}

fn append(path: &Path, header: &[u8; 4], bytes: &[u8]) -> std::io::Result<()> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    let mut file = fs::File::options().create(true).append(true).open(path)?;
    // Un seul `write` par fiche : une app coupée en route laisse au plus une fin tronquée.
    if file.metadata()?.len() == 0 {
        file.write_all(&[header, bytes].concat())
    } else {
        file.write_all(bytes)
    }
}

/// FNV-1a : une empreinte STABLE d'une version de Rust à l'autre (elle va sur le disque).
pub(crate) fn fingerprint(text: &str) -> u64 {
    text.bytes().fold(0xcbf2_9ce4_8422_2325, |hash, byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x0000_0100_0000_01b3)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const HEADER: &[u8; 4] = b"TST1";

    fn file(rows: &[(u64, [u8; 3])]) -> Vec<u8> {
        let mut out = HEADER.to_vec();
        for (key, row) in rows {
            out.extend_from_slice(&key.to_le_bytes());
            out.extend_from_slice(row);
        }
        out
    }

    #[test]
    fn a_torn_end_or_another_version_is_forgotten() {
        let mut bytes = file(&[(7, [1, 2, 3]), (9, [4, 5, 6])]);
        bytes.truncate(bytes.len() - 2);
        let rows = Rows::<3>::read(&bytes, HEADER);
        assert_eq!((rows.order.as_slice(), rows.map[&7]), (&[7][..], [1, 2, 3]));
        assert!(Rows::<3>::read(&bytes, b"TST2").order.is_empty());
        assert!(Rows::<3>::read(b"", HEADER).order.is_empty());
    }

    #[test]
    fn the_table_never_grows_past_its_bound() {
        let mut rows = Rows::<3>::default();
        for key in 0..=10 {
            rows.insert(key, [key as u8; 3]);
        }
        let bytes = rows.trim(10, HEADER).expect("trop plein");
        assert_eq!(rows.order, [5, 6, 7, 8, 9, 10]);
        assert_eq!(Rows::<3>::read(&bytes, HEADER).order, rows.order);
    }

    #[test]
    fn it_survives_a_relaunch() {
        static FIRST: Table<3> = Table::new(HEADER, 10);
        static SECOND: Table<3> = Table::new(HEADER, 10);
        let path = std::env::temp_dir().join(format!("tentacle-table-{}.bin", std::process::id()));
        let _ = fs::remove_file(&path);
        FIRST.set_file(path.clone());
        FIRST.put(1, [9, 9, 9]);
        FIRST.put(2, [8, 8, 8]);
        SECOND.set_file(path.clone());
        let ready = std::time::Instant::now();
        while SECOND.get(2).is_none() && ready.elapsed().as_secs() < 5 {
            std::thread::yield_now();
        }
        assert_eq!((SECOND.get(1), SECOND.get(2)), (Some([9, 9, 9]), Some([8, 8, 8])));
        assert_eq!(SECOND.latest(5), [[8, 8, 8], [9, 9, 9]]);
        assert_eq!(SECOND.latest(1), [[8, 8, 8]]);
        let _ = fs::remove_file(&path);
    }
}
