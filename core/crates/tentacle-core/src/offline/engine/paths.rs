//! Racine de stockage, arborescence et chemins sûrs.
//!
//! Portage de `core/paths.ts` (offline-core). Tous les chemins stockés en
//! base sont RELATIFS à la racine et confinés à `media/` ou `meta/`.
//! `safe_join` est la seule chose qui empêche une traversée de dossier : ces
//! chemins viennent de la base, mais la base a été remplie à partir
//! d'identifiants venus d'un serveur.

use super::error::EngineResult;
use super::files::{FsResult, Volume};

pub const STORAGE_ROOT_KEY: &str = "storage_root";

/// Marge de sécurité : jamais moins de 2 Gio laissés libres sur le disque.
pub const CAPACITY_MARGIN_BYTES: i64 = 2 * 1024 * 1024 * 1024;

/// Seuls préfixes admis sous la racine.
const PREFIXES: [&str; 2] = ["media", "meta"];

/// Un chemin relatif refusé (`invalid-path`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InvalidPath;

/// Crée `media/` et `meta/` sous la racine.
pub fn ensure_layout(volume: &Volume) -> FsResult<()> {
    for sub in PREFIXES {
        volume.files.mkdirp(&volume.files.join(&[&volume.root, sub]))?;
    }
    Ok(())
}

/// Assez de place pour `needed` octets en respectant la marge ?
/// STRICTEMENT supérieur : un fichier annoncé est rarement exact à l'octet.
pub fn has_capacity(needed: i64, free: i64, margin: i64) -> bool {
    free > needed + margin
}

/// Joint un chemin RELATIF sous la racine en refusant toute traversée.
///
/// Trois barrières, dans cet ordre : aucun `%` (une séquence encodée serait
/// décodée plus tard par quelqu'un d'autre), un premier composant `media` ou
/// `meta`, aucun composant qui ne soit un nom simple. Le résultat est
/// revérifié comme étant SOUS la racine — c'est l'invariant qui compte.
pub fn safe_join(volume: &Volume, rel: &str) -> Result<String, InvalidPath> {
    if rel.is_empty() || rel.contains('%') {
        return Err(InvalidPath);
    }
    let segments: Vec<&str> = rel.split(['/', '\\']).collect();
    if !PREFIXES.contains(&segments[0]) {
        return Err(InvalidPath);
    }
    // Vide = séparateur doublé ou chemin absolu ; `:` = lettre de lecteur ou
    // flux de données alternatif NTFS.
    if segments
        .iter()
        .any(|segment| segment.is_empty() || *segment == "." || *segment == ".." || segment.contains(':'))
    {
        return Err(InvalidPath);
    }
    let files = &volume.files;
    let base = files.join(&[&volume.root]);
    let mut parts = vec![base.as_str()];
    parts.extend(&segments);
    let joined = files.join(&parts);
    let root_with_sep = if base.ends_with(files.sep()) {
        base.clone()
    } else {
        format!("{base}{}", files.sep())
    };
    if joined.starts_with(&root_with_sep) {
        Ok(joined)
    } else {
        Err(InvalidPath)
    }
}

/// Supprime le fichier final ET son éventuel `.part`. Déjà absent : pas une
/// erreur — c'est même le cas courant après un échec de transfert.
pub fn remove_media_file(volume: &Volume, rel: &str) -> EngineResult<()> {
    let target = safe_join(volume, rel)?;
    volume.files.remove(&target)?;
    volume.files.remove(&format!("{target}.part"))?;
    Ok(())
}

/// Supprime récursivement le dossier de méta d'un item.
pub fn remove_item_meta_dir(volume: &Volume, item_id: &str) -> EngineResult<()> {
    remove_item_dir(volume, "meta", item_id)
}

/// Supprime récursivement le dossier média d'un item (side-cars compris).
pub fn remove_item_media_dir(volume: &Volume, item_id: &str) -> EngineResult<()> {
    remove_item_dir(volume, "media", item_id)
}

fn remove_item_dir(volume: &Volume, kind: &str, item_id: &str) -> EngineResult<()> {
    let dir = safe_join(volume, &format!("{kind}/{item_id}"))?;
    volume.files.remove_tree(&dir)?;
    Ok(())
}

/// Le fichier existe-t-il ? Confinement compris.
pub fn media_file_exists(volume: &Volume, rel: &str) -> bool {
    safe_join(volume, rel).is_ok_and(|target| volume.files.exists(&target))
}
