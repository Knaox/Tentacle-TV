//! « Qui regarde ? » et un serveur qui ne répond pas — règle de Damien
//! (28/10), commune au mobile, au bureau et au navigateur : on n'y reste
//! JAMAIS bloqué sur « serveur inaccessible ». Trois sorties, toujours dites :
//! réessayer ; continuer hors ligne — seulement là où le hors ligne existe et
//! si le COMPTE DE L'APPAREIL a quelque chose de gardé ici (jamais un profil,
//! jamais un compte à qui le serveur refuse `keepOffline`) ; se déconnecter.
//!
//! Portage à l'identique de `rights/pickerUnreachable.ts` (offline-core).

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::offline_owner::{OfflineKeepRight, OfflineSurfaceInput, offline_surface_of};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct OfflinePickerUnreachableInput {
    /// La plateforme a un hors ligne (bureau, mobile).
    pub offline_supported: bool,
    /// Le droit `keepOffline` du compte de l'appareil, d'après le dernier mot retenu.
    pub keep_right: OfflineKeepRight,
    /// Le compte de l'appareil a au moins un titre complet ici ; `null` : pas encore su.
    pub has_content: Option<bool>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct OfflinePickerUnreachableExits {
    /// Toujours vrai.
    pub retry: bool,
    pub go_offline: bool,
    /// Toujours vrai.
    pub sign_out: bool,
}

pub fn picker_unreachable_exits(input: &OfflinePickerUnreachableInput) -> OfflinePickerUnreachableExits {
    let has_content = input.has_content == Some(true);
    let surface = offline_surface_of(&OfflineSurfaceInput {
        profile_session: false,
        keep_right: input.keep_right,
        engine_can_keep: false,
        has_content,
    });
    OfflinePickerUnreachableExits {
        retry: true,
        go_offline: input.offline_supported && has_content && surface.visible,
        sign_out: true,
    }
}
