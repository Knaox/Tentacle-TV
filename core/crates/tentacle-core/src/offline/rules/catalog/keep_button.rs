//! Le bouton « GARDER HORS LIGNE » d'une carte (le plateau du survol, la mini-carte d'aperçu) selon ce
//! que l'appareil garde du titre (L-14, vague 4L) — portage de `apps/web/src/downloads/CardDownloadAction.tsx`
//! pour un film ou un épisode. Le geste ne change pas (un titre pris en charge mène aux transferts,
//! `keep_offered`) : seuls le glyphe, son ton et son libellé disent l'état.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::device_index::DeviceItemState;

/// Ce que montre le bouton.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "OfflineKeepButtonLook")]
pub struct KeepButtonLook {
    /// Le glyphe PLEIN (« fait ») : le titre est sur l'appareil, ou en route.
    pub done: bool,
    /// Sur l'appareil, prêt à lire : le vert constant des pastilles posées sur média.
    pub on_device: bool,
    /// En route (en file, en transfert, en pause, en échec — l'écran des transferts relance l'échec) :
    /// le point immobile au dégradé de jauge.
    pub in_flight: bool,
    /// Le libellé (infobulle, accessibilité), clé i18n.
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub label_key: crate::wire::FixedStr,
}

/// Le bouton d'un film ou d'un épisode dans cet état (`None` : rien sur l'appareil).
pub fn keep_button_look(state: Option<DeviceItemState>, episode: bool) -> KeepButtonLook {
    match state {
        Some(DeviceItemState::Complete) => KeepButtonLook {
            done: true,
            on_device: true,
            in_flight: false,
            label_key: "downloads:cardDownloadOnDevice",
        },
        Some(DeviceItemState::Active | DeviceItemState::Error) => KeepButtonLook {
            done: true,
            on_device: false,
            in_flight: true,
            label_key: "downloads:cardDownloadActive",
        },
        None => KeepButtonLook {
            done: false,
            on_device: false,
            in_flight: false,
            label_key: if episode {
                "downloads:episodeDownload"
            } else {
                "downloads:download"
            },
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn un_episode_sur_l_appareil_dit_qu_il_y_est_en_vert() {
        let look = keep_button_look(Some(DeviceItemState::Complete), true);
        assert!(look.done && look.on_device && !look.in_flight);
        assert_eq!(look.label_key, "downloads:cardDownloadOnDevice");
    }

    #[test]
    fn en_route_ou_en_echec_le_glyphe_est_plein_et_le_point_le_dit() {
        for state in [DeviceItemState::Active, DeviceItemState::Error] {
            let look = keep_button_look(Some(state), false);
            assert!(look.done && look.in_flight && !look.on_device);
            assert_eq!(look.label_key, "downloads:cardDownloadActive");
        }
    }

    #[test]
    fn rien_sur_l_appareil_le_bouton_d_avant() {
        let episode = keep_button_look(None, true);
        assert!(!episode.done && !episode.on_device && !episode.in_flight);
        assert_eq!(episode.label_key, "downloads:episodeDownload");
        assert_eq!(keep_button_look(None, false).label_key, "downloads:download");
    }
}
