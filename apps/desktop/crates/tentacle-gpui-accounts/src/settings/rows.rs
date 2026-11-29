//! Les LIGNES d'une rubrique et les résultats de la recherche : les mots du catalogue du moteur,
//! la portée de chaque réglage, son contrôle quand il est écrit.
use gpui::{Context, IntoElement, ParentElement, SharedString, Styled, Window, div, px};
use tentacle_client::SettingsHere;
use tentacle_gpui_kit::{settings_slot, t, theme};

use super::appearance::{self, ThemeChoice};
use super::controls::choice_tiles;
use super::group::{Fold, SettingRow, group};
use super::page::{SettingsPage, text_of};

/// Une ligne que l'état de l'appareil retire (`TrailerPreviewSetting` : le délai n'existe que
/// les aperçus allumés).
fn shown_here(setting: &str, previews_on: bool) -> bool {
    setting != "trailerPreviewDelay" || previews_on
}

impl SettingsPage {
    /// La ligne d'un réglage : ses mots du catalogue, sa portée, son contrôle s'il est écrit.
    fn row(
        &self,
        here: &SettingsHere,
        entry: &tentacle_client::WideSettingEntry,
        group_scope: Option<&str>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> SettingRow {
        let scope = entry.scope.clone().filter(|scope| Some(scope.as_str()) != group_scope);
        let _ = here;
        let mut label: SharedString = text_of(&entry.label.ns, &entry.label.key).into();
        let mut description: SharedString = text_of(&entry.description.ns, &entry.description.key).into();
        // `OctaveAppearanceFields`, `OctaveStartupSetting` : le libellé seul, sans phrase (CEF ne la rend pas).
        if entry.id == "octaveAppearance" || entry.id == "octaveStartup" {
            description = SharedString::default();
        }
        // La famille partagée : son titre (« Ma famille »), sa phrase, la liste des profils.
        let mut family_list = None;
        if entry.id == "familyProfiles"
            && let Some((title, caption, list)) = self.family_view(cx)
        {
            label = title;
            description = caption.unwrap_or_default();
            family_list = Some(list);
        }
        // « Mon code PIN » : l'état (cadenas) sous la phrase, le bouton à droite.
        let mut pin_line = None;
        if entry.id == "familyPin"
            && let Some(has_pin) = self.own_has_pin(cx)
        {
            let (state, button) = super::own_pin_line::own_pin_line(cx.entity().downgrade(), has_pin);
            pin_line = Some((state, button));
        }
        let (pin_state, pin_button) = pin_line.map_or((None, None), |(state, button)| (Some(state), Some(button)));
        let control = match entry.id.as_str() {
            "familyPin" => pin_state,
            "pairedDevices" => self.paired_devices(cx),
            "familyLeave" => match &self.docs.direct_family {
                Some(pane) => super::family_direct::DirectFamilyPane::exit(pane, cx),
                None => self.leave_control(cx),
            },
            "password" => Some(self.password.clone().into_any_element()),
            "libraryTracks" => Some(self.tracks.clone().into_any_element()),
            "linkedAccounts" => self.linked_accounts(cx),
            "familyProfiles" => family_list
                .or_else(|| self.docs.direct_family.clone().map(gpui::IntoElement::into_any_element))
                .or_else(|| self.family_refusal(cx)),
            "dataSaver" => Some(self.data_saver(cx)),
            "recoBalance" => self.reco_balance(cx),
            "playbackMode" => self.playback_mode(cx),
            "skipPassages" => self.skip_passages(cx),
            "heroSource" => self.hero_source(cx),
            "octaveStartup" => self.octave_startup(cx),
            "octaveAppearance" => self.octave_appearance(cx),
            "homeRows" => self.home_rows(cx),
            "upNext" => self.up_next(cx),
            "stillWatching" => self.still_watching_panel(cx),
            "theme" => Some(
                choice_tiles("theme", appearance::chosen(cx).id(), appearance::theme_tiles(), |id| {
                    Box::new(move |_, window, cx| appearance::choose(ThemeChoice::from_id(id), window, cx))
                })
                .into_any_element(),
            ),
            // Fournie par moi pour Octave : ici, sa place est à droite seulement.
            "interfaceLanguage" => None,
            // Une ligne dont une AUTRE zone sait le contrôle (les Téléchargements : `parcourir`) :
            // `<id>` sous la phrase, `<id>.trailing` à droite (`SettingItem` : enfant, `trailing`).
            setting => settings_slot::render(setting, window, cx),
        };
        let trailing = match entry.id.as_str() {
            "interfaceLanguage" => Some(super::language::shared(cx).into_any_element()),
            "trailerPreviews" => Some(self.trailer_previews(cx)),
            "liquidGlass" => Some(self.liquid_glass(cx)),
            "recoReset" => Some(self.reco_reset()),
            "stillWatching" => self.still_watching_toggle(cx),
            "familyPin" => pin_button,
            "cardDensity" => self.card_density(cx),
            "changeServer" => Some(self.change_server_button()),
            "pairedDevices" => Some(self.pair_device_button(cx)),
            "clearCache" => Some(self.clear_cache_button(cx)),
            "deleteAccount" => Some(self.delete_account_button(cx)),
            "trailerPreviewDelay" => Some(self.trailer_delay(cx)),
            setting if super::reco_rows::reco_key(setting).is_some() => self.reco_toggle(setting, cx),
            "askAtLaunch" => {
                let (said, toggle) = self.ask_at_launch(cx);
                description = said;
                toggle
            }
            setting => settings_slot::render(&format!("{setting}.trailing"), window, cx),
        };
        SettingRow {
            id: entry.id.clone(),
            label,
            description,
            scope,
            trailing,
            control,
        }
    }

    pub(super) fn groups(
        &self,
        here: &SettingsHere,
        selected: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> gpui::Div {
        let mut body = div().max_w(px(768.0));
        let previews_on = super::device_rows::previews_on(cx);
        for section in here.view.sections.iter().filter(|section| section.id == selected) {
            for found in &section.groups {
                // La portée commune : toutes les lignes la partagent.
                let mut scopes: Vec<&str> = found
                    .entries
                    .iter()
                    .filter_map(|entry| entry.scope.as_deref())
                    .collect();
                scopes.dedup();
                let only = (scopes.len() == 1).then(|| scopes[0]);
                let shown: Vec<_> = found
                    .entries
                    .iter()
                    .filter(|entry| shown_here(&entry.id, previews_on))
                    .collect();
                // « Avancé » : ce qu'on ne règle presque jamais, replié — nommé, jamais retiré.
                let (folded, plain): (Vec<_>, Vec<_>) =
                    shown.into_iter().partition(|entry| entry.advanced == Some(true));
                let mut rows: Vec<SettingRow> = plain
                    .into_iter()
                    .map(|entry| self.row(here, entry, only, window, cx))
                    .collect();
                // H-21 (`erreurs`) : « Ne plus m'informer des mises à jour », HORS catalogue (il est tenu à
                // l'identique du web, qui n'a pas ce réglage), dans « Cet appareil » à côté de « Vider le
                // cache ». Son interrupteur vient de la coquille (`update_ui`).
                if found.entries.iter().any(|entry| entry.id == "clearCache")
                    && let Some(toggle) = settings_slot::render("appUpdateQuiet.trailing", window, cx)
                {
                    rows.push(SettingRow {
                        id: "appUpdateQuiet".to_owned(),
                        label: t!("appUpdate:quietLabel").into(),
                        description: t!("appUpdate:quietDescription").into(),
                        scope: (only != Some("device")).then(|| "device".to_owned()),
                        trailing: Some(toggle),
                        control: None,
                    });
                }
                let fold = (!folded.is_empty()).then(|| {
                    let names: Vec<String> = folded
                        .iter()
                        .map(|entry| text_of(&entry.label.ns, &entry.label.key))
                        .collect();
                    let key = found.id.clone();
                    // « Avancé » des passages ouvert d'emblée quand les réglages n'étaient plus ceux d'un
                    // mode À L'ARRIVÉE (`defaultOpen={custom}`) — tant qu'on ne l'a pas ouvert ou fermé.
                    let touched = format!("{key}.touched");
                    let open = if self.open_folds.contains(&touched) {
                        self.open_folds.contains(&key)
                    } else {
                        self.open_folds.contains(&key)
                            || (self.custom_mode.on_arrival && folded.iter().any(|entry| entry.id == "skipPassages"))
                    };
                    Fold {
                        open,
                        summary: t!("settingsWeb:advanced.summary", list = names.join(", ")).into(),
                        rows: folded
                            .into_iter()
                            .map(|entry| self.row(here, entry, only, window, cx))
                            .collect(),
                        on_toggle: Box::new(cx.listener(move |page, _, _, cx| {
                            page.open_folds.insert(touched.clone());
                            if open {
                                page.open_folds.remove(&key);
                            } else {
                                page.open_folds.insert(key.clone());
                            }
                            cx.notify();
                        })),
                    }
                });
                // `OctaveStartupSetting` : sa carte s'intitule « Octave » (`music:mode.startupTitle`).
                let title = if found.id == "startup" {
                    t!("music:mode.startupTitle")
                } else {
                    text_of(&found.title.ns, &found.title.key)
                };
                // Les cartes d'Octave ont leur légende dessous (`SettingsCard caption`).
                let caption = match found.id.as_str() {
                    "octave" => Some(t!("octaveShell:appearance.caption")),
                    "startup" => Some(t!("music:mode.startupCaption")),
                    _ => None,
                };
                body = body.child(group(&found.id, title.into(), only, rows, fold, window));
                // La carte d'Octave a sa légende 8 dessous (`SettingsCard caption`, 12 / 20 tertiaire) : le
                // groupe garde 36 sous lui.
                if let Some(caption) = caption {
                    body = body.child(
                        div()
                            .mt(px(-28.0))
                            .mb(px(36.0))
                            .px(px(4.0))
                            .max_w(px(538.0))
                            .text_size(px(12.0))
                            .line_height(px(20.0))
                            .text_color(theme::palette().text_tertiary)
                            .child(caption),
                    );
                }
            }
        }
        // La légende des portées (`settingsWeb:scopeLegend`) n'est rendue nulle part dans CEF.
        body
    }

    pub(super) fn results(
        &self,
        here: &SettingsHere,
        query: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> gpui::Div {
        let p = theme::palette();
        let hits = self.hits.get().cloned().unwrap_or_default();
        if hits.is_empty() {
            if self.hits.is_loading() {
                return div();
            }
            return div()
                .rounded(theme::RADIUS_2XL)
                .bg(p.surface_1)
                .px(px(20.0))
                .py(px(24.0))
                .child(
                    div()
                        .text_size(px(15.0))
                        .font_weight(theme::WEIGHT_SEMIBOLD)
                        .text_color(p.text_primary)
                        .child(t!("settingsWeb:search.empty", query = query)),
                )
                .child(
                    div()
                        .mt(px(4.0))
                        .text_size(px(13.0))
                        .text_color(p.text_secondary)
                        .child(t!("settingsWeb:search.emptyHint")),
                );
        }
        let mut rows = Vec::new();
        for hit in &hits {
            let found = here
                .view
                .sections
                .iter()
                .find(|section| section.id == hit.section_id)
                .and_then(|section| {
                    let group = section.groups.iter().find(|group| group.id == hit.group_id)?;
                    group.entries.iter().find(|entry| entry.id == hit.entry_id)
                });
            if let Some(entry) = found {
                rows.push(self.row(here, entry, None, window, cx));
            }
        }
        div()
            .max_w(px(768.0))
            .child(
                div()
                    .mb(px(12.0))
                    .px(px(4.0))
                    .text_size(px(14.0))
                    .line_height(px(20.0))
                    .text_color(p.text_tertiary)
                    .child(t!("settingsWeb:search.count", count = hits.len())),
            )
            .child(group("search", SharedString::default(), None, rows, None, window))
    }
}
