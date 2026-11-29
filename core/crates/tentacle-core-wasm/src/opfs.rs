//! Le stockage PERSISTANT de la page : SQLite sur OPFS (le système de
//! fichiers privé de l'origine), par des poignées synchrones.
//!
//! Contraintes du navigateur, pas des choix : contexte sécurisé, Worker dédié
//! (les poignées synchrones n'existent pas sur le fil de la page), une seule
//! connexion par base. D'où la règle : sur le web, le cœur vit dans un Worker.

use serde_json::Value;
use sqlite_wasm_rs::WasmOsCallback;
use sqlite_wasm_vfs::sahpool::{OpfsSAHPoolCfgBuilder, install};

/// Ce que l'hôte écrit dans `databaseVfs` pour demander OPFS.
const REQUESTED: &str = "opfs";
/// Le nom sous lequel SQLite connaît ce stockage, et son dossier dans OPFS.
const VFS_NAME: &str = "tentacle-opfs";
const DIRECTORY: &str = ".tentacle-core";

/// Prépare le stockage demandé par la configuration et rend la configuration
/// à donner au cœur (`databaseVfs` y devient le nom du VFS installé).
/// En erreur : le code de démarrage (1 configuration, 2 stockage).
pub async fn prepare(config_json: &str) -> Result<String, u32> {
    let mut config: Value = serde_json::from_str(config_json).map_err(|_| 1_u32)?;
    if config.get("databaseVfs").and_then(Value::as_str) != Some(REQUESTED) {
        return Ok(config_json.to_owned());
    }
    let options = OpfsSAHPoolCfgBuilder::new()
        .vfs_name(VFS_NAME)
        .directory(DIRECTORY)
        .build();
    // `false` : le VFS par défaut (mémoire) reste celui des bases sans nom de VFS.
    install::<WasmOsCallback>(&options, false).await.map_err(|_| 2_u32)?;
    config["databaseVfs"] = Value::from(VFS_NAME);
    Ok(config.to_string())
}
