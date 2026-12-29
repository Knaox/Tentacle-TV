//! LA PHOTO DU COMPTE, gardée sur l'appareil : hors ligne, l'adresse de Jellyfin échoue, et l'initiale dans une app
//! pourtant utilisable donne l'impression d'être déconnecté.
//!
//! `offline-avatars/<compte>-<étiquette>.jpg`, à côté de la racine des titres et HORS d'elle : « tout retirer » n'efface
//! pas un visage. Le nom porte l'étiquette de la photo : une photo changée ou retirée ne revient pas hors ligne, et une
//! copie déjà faite pour celle du moment ne se refait pas. Aucun secret. ⚠️ Dossier et noms sont ceux des téléphones
//! d'aujourd'hui, que l'écran relit (`avatarCacheNames.ts`).

use serde_json::Value;

use super::engine::files::{FileStore, Volume};
use super::photo::fetch::bytes;
use super::runtime::local::{viewer, with_base};
use crate::context::CoreContext;
use crate::jellyfin::JellyfinRequest;

const FOLDER: &str = "offline-avatars";
/// Au-delà, ce n'est pas la photo qu'on croit. Un personnage de la galerie part en PNG 512 × 512, environ 550 Kio.
const MAX_BYTES: usize = 2 * 1024 * 1024;

/// Lettres et chiffres seulement ; rien s'il n'en reste pas.
fn stem(value: &str) -> Option<String> {
    let kept: String = value.chars().filter(char::is_ascii_alphanumeric).collect();
    (!kept.is_empty()).then_some(kept)
}

fn file_name(user_id: &str, tag: &str) -> Option<String> {
    Some(format!("{}-{}.jpg", stem(user_id)?, stem(tag)?))
}

/// Ses copies de toute étiquette, leurs restes d'écriture, et la copie sans étiquette des versions d'avant. Le séparateur
/// écarte un compte dont le nom commence pareil.
fn belongs(name: &str, user_id: &str) -> bool {
    let rest = stem(user_id).and_then(|user| name.strip_prefix(&user).map(str::to_owned));
    rest.is_some_and(|rest| rest.starts_with(['-', '.']))
}

/// Les octets d'une image finissent-ils là où leur format le dit ? Un cache disque a gardé 139 Ko d'une photo de 556 : elle
/// s'affichait rognée, et son adresse immuable ne la redemandait jamais. Un format qu'on ne sait pas clore passe.
fn whole_image(bytes: &[u8]) -> bool {
    const PNG: &[u8] = &[0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a];
    const PNG_END: &[u8] = &[b'I', b'E', b'N', b'D', 0xae, 0x42, 0x60, 0x82];
    if bytes.starts_with(PNG) {
        return bytes.ends_with(PNG_END);
    }
    if bytes.starts_with(&[0xff, 0xd8]) {
        // Quelques encodeurs laissent des octets nuls derrière la fin.
        let end = bytes.iter().rposition(|byte| *byte != 0).map_or(0, |last| last + 1);
        return bytes[..end].ends_with(&[0xff, 0xd9]);
    }
    if bytes.starts_with(b"RIFF") && bytes.get(8..12) == Some(b"WEBP") {
        let announced = u32::from_le_bytes([bytes[4], bytes[5], bytes[6], bytes[7]]);
        return bytes.len() as u64 >= u64::from(announced) + 8;
    }
    if bytes.starts_with(b"GIF8") {
        return bytes.ends_with(b";");
    }
    !bytes.is_empty()
}

fn folder(volume: &Volume) -> String {
    let files = volume.files.as_ref();
    files.join(&[&files.dirname(&volume.root), FOLDER])
}

/// Ne laisse de ce compte que `keep`.
fn prune(files: &dyn FileStore, folder: &str, user_id: &str, keep: Option<&str>) {
    for name in files.list_files(folder) {
        if belongs(&name, user_id) && Some(name.as_str()) != keep {
            let _ = files.remove(&files.join(&[folder, &name]));
        }
    }
}

/// Aligne la copie sur le compte gardé. Au mieux : hors ligne, l'appel échoue et la copie d'avant reste. Un compte
/// illisible, ou d'un autre, ne prouve aucun retrait.
pub async fn follow(context: &CoreContext) {
    let Some(user_id) = viewer(context).ok().flatten() else {
        return;
    };
    let Some(session) = context.session.current().filter(|session| session.user.id == user_id) else {
        return;
    };
    let Ok(volume) = with_base(context, |opened| Ok(opened.volume.clone())) else {
        return;
    };
    let (files, folder) = (volume.files.as_ref(), folder(&volume));
    let tag = (session.user.raw.get("PrimaryImageTag").and_then(Value::as_str)).filter(|tag| !tag.is_empty());
    let Some(tag) = tag else {
        return prune(files, &folder, &user_id, None);
    };
    let Some(name) = file_name(&user_id, tag) else {
        return;
    };
    let target = files.join(&[&folder, &name]);
    if files.size(&target).is_some_and(|size| size > 0) {
        return prune(files, &folder, &user_id, Some(&name));
    }
    let Ok(jellyfin) = context.jellyfin() else {
        return;
    };
    // La même que l'écran : l'image montrée et la copie ne divergent pas.
    let request = JellyfinRequest::get(format!("/Users/{user_id}/Images/Primary"))
        .query("tag", tag)
        .query("quality", "90")
        .query("maxWidth", "200");
    let Some(photo) = bytes(&jellyfin, request).await else {
        return;
    };
    if photo.len() > MAX_BYTES || !whole_image(&photo) {
        return;
    }
    // À côté, puis renommée : une coupure pendant l'écriture laisserait sinon une image tronquée.
    let writing = format!("{target}.part");
    let written = files
        .mkdirp(&folder)
        .and_then(|()| files.write_bytes(&writing, &photo))
        .and_then(|()| files.rename(&writing, &target));
    if written.is_ok() {
        prune(files, &folder, &user_id, Some(&name));
    }
}

/// Ce compte quitte l'appareil : son visage aussi.
pub fn forget(context: &CoreContext) {
    let Some(user_id) = viewer(context).ok().flatten() else {
        return;
    };
    if let Ok(volume) = with_base(context, |opened| Ok(opened.volume.clone())) {
        prune(volume.files.as_ref(), &folder(&volume), &user_id, None);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::offline::engine::testing::MemoryFiles;

    #[test]
    fn a_copy_is_named_after_its_photo_and_belongs_to_one_account() {
        assert_eq!(file_name("ab-12", "t/ag").as_deref(), Some("ab12-tag.jpg"));
        assert_eq!(file_name("ab12", ""), None);
        for name in ["ab12-tag.jpg", "ab12-tag.jpg.part", "ab12.jpg"] {
            assert!(belongs(name, "ab12"));
        }
        assert!(!belongs("ab123-tag.jpg", "ab12"));
        assert!(!belongs("ab12.jpg", ""));
    }

    #[test]
    fn a_cut_image_is_never_taken_for_a_whole_one() {
        let jpeg = [0xff, 0xd8, 1, 2, 0xff, 0xd9, 0, 0];
        assert!(whole_image(&jpeg) && !whole_image(&jpeg[..5]));
        let png = [
            &[0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a][..],
            b"corps",
            b"IEND\xae\x42\x60\x82",
        ]
        .concat();
        assert!(whole_image(&png) && !whole_image(&png[..png.len() - 1]));
        let webp = [b"RIFF".as_slice(), &6_u32.to_le_bytes(), b"WEBP", b"xy"].concat();
        assert!(whole_image(&webp) && !whole_image(&webp[..13]));
        assert!(whole_image(b"GIF89a;") && !whole_image(b"GIF89a"));
        assert!(whole_image(b"autre format") && !whole_image(b""));
    }

    #[test]
    fn the_others_go_and_only_this_account_is_touched() {
        let files = MemoryFiles::default();
        for name in ["ab12-old.jpg", "ab12.jpg", "ab12-new.jpg", "cd34-tag.jpg"] {
            files.write_bytes(&format!("/a/{name}"), b"x").expect("écrit");
        }
        prune(&files, "/a", "ab12", Some("ab12-new.jpg"));
        assert_eq!(files.list_files("/a"), ["ab12-new.jpg", "cd34-tag.jpg"]);
        prune(&files, "/a", "ab12", None);
        assert_eq!(files.list_files("/a"), ["cd34-tag.jpg"]);
    }
}
