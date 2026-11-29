//! Le contenu des rubriques de la politique Jellyfin (`GroupBodies.tsx`, `LibrariesBody.tsx`) :
//! le compte, les bibliothèques, la lecture, le hors ligne, la gestion. Chaque geste s'écrit
//! aussitôt (un correctif, jamais la politique entière).
use gpui::{AnyElement, Context, Div, IntoElement, ParentElement, Styled, div, px};
use serde_json::{Value, json};
use tentacle_client::{AdminUserSheet, SYNC_PLAY_ACCESS, parental_model, user_octave_rights};
use tentacle_gpui_kit::t;

use super::UserSheet;
use super::numbers::MBITS;
use super::rows::{check_list, check_row, choice_row, labelled, quiet, right_error, toggle_row};

pub(super) fn flag(rights: &Value, field: &str) -> bool {
    rights[field] == Value::Bool(true)
}

pub(super) fn strings(rights: &Value, field: &str) -> Vec<String> {
    rights[field]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .map(str::to_owned)
        .collect()
}

/// Le corps d'une rubrique : ses réglages, espacés de 20 (`space-y-5 px-4 pb-5 pt-1`).
pub(super) fn body() -> Div {
    div()
        .px(px(16.0))
        .pb(px(20.0))
        .pt(px(4.0))
        .flex()
        .flex_col()
        .gap(px(20.0))
}

impl UserSheet {
    /// `ToggleRight` : le droit oui / non d'un champ de la politique. `words` : un autre nom et une
    /// autre aide pour le MÊME champ (rubrique « Musique · Octave »).
    pub(super) fn toggle_right(
        &self,
        scope: &str,
        field: &'static str,
        rights: &Value,
        view: &AdminUserSheet,
        words: Option<(String, String)>,
        cx: &mut Context<Self>,
    ) -> Div {
        let on = flag(rights, field);
        let locked = view.locked.contains(&field);
        let (label, hint) = words.unwrap_or_else(|| {
            (
                t!(&format!("userRights:fields.{field}.label")),
                if locked {
                    t!(&format!("userRights:self.{field}"))
                } else {
                    t!(&format!("userRights:fields.{field}.hint"))
                },
            )
        });
        toggle_row(
            format!("right-{scope}-{field}"),
            label,
            hint,
            on,
            locked || self.is_pending(field),
            self.error_for(field),
            cx.listener(move |sheet, _, _, cx| sheet.write_field(field, json!(!on), cx)),
        )
    }

    /// Une liste de bibliothèques à cocher, écrite dans `field`. `with_missing` (« Bibliothèques »
    /// seulement, `withMissing`) : un identifiant permis que Jellyfin ne connaît plus reste
    /// décochable (« Bibliothèque disparue ») — jamais dans une liste PARTIELLE (la musique).
    #[allow(clippy::too_many_arguments)]
    pub(super) fn folder_list(
        &self,
        scope: &str,
        field: &'static str,
        words: (String, String, String),
        items: Vec<(String, String, Option<String>)>,
        with_missing: bool,
        rights: &Value,
        cx: &mut Context<Self>,
    ) -> Div {
        let value = strings(rights, field);
        let disabled = self.is_pending(field);
        let known: Vec<&String> = items.iter().map(|(id, ..)| id).collect();
        let missing: Vec<(String, String, Option<String>)> = value
            .iter()
            .filter(|id| with_missing && !known.contains(id))
            .map(|id| (id.clone(), t!("userRights:libraries.unknown"), None))
            .collect();
        let rows: Vec<AnyElement> = items
            .into_iter()
            .chain(missing)
            .map(|(id, name, detail)| {
                let on = value.contains(&id);
                let current = value.clone();
                let row_id = format!("right-{scope}-{field}-{id}");
                check_row(
                    row_id,
                    name,
                    detail,
                    on,
                    disabled,
                    cx.listener(move |sheet, _, _, cx| {
                        let next = parental_model::toggle_in_list(&current, &id, !on);
                        sheet.write_field(field, json!(next), cx);
                    }),
                )
                .into_any_element()
            })
            .collect();
        let (title, hint, empty) = words;
        check_list(title, hint, empty, rows).children(right_error(self.error_for(field)))
    }

    /// Le compte : qui il est pour Jellyfin, d'où et combien de fois il se connecte.
    fn account_body(&self, rights: &Value, view: &AdminUserSheet, cx: &mut Context<Self>) -> Div {
        body()
            .child(self.toggle_right("account", "isAdministrator", rights, view, None, cx))
            .child(self.toggle_right("account", "isDisabled", rights, view, None, cx))
            .child(self.toggle_right("account", "enableRemoteAccess", rights, view, None, cx))
            .child(self.number_right("maxActiveSessions", None, cx))
            .child(self.number_right("loginAttemptsBeforeLockout", None, cx))
    }

    /// Les bibliothèques, par NOM et par type : « Toutes », ou une case par bibliothèque.
    fn libraries_body(&self, rights: &Value, view: &AdminUserSheet, cx: &mut Context<Self>) -> Div {
        let mut out = body().child(self.toggle_right("libraries", "enableAllFolders", rights, view, None, cx));
        if !flag(rights, "enableAllFolders") {
            let items = view
                .libraries
                .iter()
                .map(|library| {
                    let detail = user_octave_rights::library_type_key(library.collection_type.as_deref())
                        .map(|kind| t!(&format!("userRights:libraries.types.{kind}")))
                        // « Musique · Musique » ne dit rien de plus : le type ne se répète pas quand il EST le nom.
                        .filter(|detail| detail.to_lowercase() != library.name.trim().to_lowercase());
                    (library.id.clone(), library.name.clone(), detail)
                })
                .collect();
            let words = (
                t!("userRights:fields.enabledFolders.label"),
                t!("userRights:fields.enabledFolders.hint"),
                t!("userRights:libraries.none"),
            );
            out = out.child(self.folder_list("libraries", "enabledFolders", words, items, true, rights, cx));
        }
        out
    }

    /// La lecture : permise ou non, ce que le serveur a le droit de convertir, le débit hors de la
    /// maison, et SyncPlay de Jellyfin — que Tentacle montre sous le nom de Watch Together.
    fn playback_body(&self, rights: &Value, view: &AdminUserSheet, cx: &mut Context<Self>) -> Div {
        let mut out = body();
        for field in [
            "enableMediaPlayback",
            "enableAudioPlaybackTranscoding",
            "enableVideoPlaybackTranscoding",
            "enablePlaybackRemuxing",
            "forceRemoteSourceTranscoding",
        ] {
            out = out.child(self.toggle_right("playback", field, rights, view, None, cx));
        }
        let current = rights["syncPlayAccess"].as_str().unwrap_or_default().to_owned();
        let pending = self.is_pending("syncPlayAccess");
        let choices: Vec<AnyElement> = SYNC_PLAY_ACCESS
            .into_iter()
            .map(|value| {
                choice_row(
                    format!("right-sync-play-{value}"),
                    t!(&format!("userRights:values.syncPlay.{value}")),
                    t!(&format!("userRights:values.syncPlayDetail.{value}")),
                    current == value,
                    pending,
                    cx.listener(move |sheet, _, _, cx| sheet.write_field("syncPlayAccess", json!(value), cx)),
                )
                .into_any_element()
            })
            .collect();
        out.child(self.number_right("remoteClientBitrateLimit", Some(MBITS), cx))
            .child(
                labelled(
                    t!("userRights:fields.syncPlayAccess.label"),
                    t!("userRights:fields.syncPlayAccess.hint"),
                )
                .child(div().mt(px(8.0)).flex().flex_col().gap(px(4.0)).children(choices))
                .children(right_error(self.error_for("syncPlayAccess"))),
            )
    }

    /// Hors ligne — la section « Téléchargements » d'avant, dans le même modèle.
    fn offline_body(&self, rights: &Value, view: &AdminUserSheet, cx: &mut Context<Self>) -> Div {
        body()
            .child(self.toggle_right("offline", "enableContentDownloading", rights, view, None, cx))
            .child(self.toggle_right("offline", "enableMediaConversion", rights, view, None, cx))
            .child(quiet(if flag(rights, "enableAllFolders") {
                t!("admin:downloadsAllLibraries")
            } else {
                t!(
                    "admin:downloadsSomeLibraries",
                    count = strings(rights, "enabledFolders").len()
                )
            }))
    }

    /// La gestion : supprimer des titres, partager ses listes par un lien public.
    fn management_body(&self, rights: &Value, view: &AdminUserSheet, cx: &mut Context<Self>) -> Div {
        let mut deletion = div().flex().flex_col().gap(px(16.0)).child(self.toggle_right(
            "management",
            "enableContentDeletion",
            rights,
            view,
            None,
            cx,
        ));
        // Sans le droit de tout supprimer, celui de supprimer dans quelques bibliothèques.
        if !flag(rights, "enableContentDeletion") {
            let items = view
                .libraries
                .iter()
                .map(|library| (library.id.clone(), library.name.clone(), None))
                .collect();
            let words = (
                t!("userRights:fields.enableContentDeletionFromFolders.label"),
                t!("userRights:fields.enableContentDeletionFromFolders.hint"),
                t!("userRights:libraries.none"),
            );
            deletion = deletion.child(self.folder_list(
                "management",
                "enableContentDeletionFromFolders",
                words,
                items,
                false,
                rights,
                cx,
            ));
        }
        body()
            .child(deletion)
            .child(self.toggle_right("management", "enablePublicSharing", rights, view, None, cx))
    }

    pub(super) fn group_body(
        &self,
        group: &'static str,
        rights: &Value,
        view: &AdminUserSheet,
        cx: &mut Context<Self>,
    ) -> Div {
        match group {
            "account" => self.account_body(rights, view, cx),
            "libraries" => self.libraries_body(rights, view, cx),
            "parental" => self.parental_body(rights, view, cx),
            "playback" => self.playback_body(rights, view, cx),
            "offline" => self.offline_body(rights, view, cx),
            _ => self.management_body(rights, view, cx),
        }
    }
}
