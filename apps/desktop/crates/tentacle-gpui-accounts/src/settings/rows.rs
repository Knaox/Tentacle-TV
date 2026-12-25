//! Les LIGNES d'une rubrique : les mots du catalogue, la portée de chaque réglage, son contrôle.
use gpui::{AnyElement, Context, IntoElement, ParentElement, SharedString, Styled, Window, div, px};
use tentacle_client::WideSettingEntry;
use tentacle_gpui_kit::bar::{self, BarAction};
use tentacle_gpui_kit::components::{Button, ButtonSize};
use tentacle_gpui_kit::{route, settings_slot, t};

use super::group::{Fold, SettingRow, group};
use super::page::{SettingsPage, text_of};
use super::placement::{Panel, Section};

/// Rares pour le catalogue, à plat ici : la maquette les montre.
const FLAT: [&str; 2] = ["skipPassages", "hardwareDecoding"];
/// Un réglage qui a son propre grand panneau.
const OWN_PANEL: [&str; 4] = ["colorTheme", "filmColors", "libraryTracks", "familyProfiles"];

/// Un contrôle posé sous sa ligne : il laisse de l'air avant la suivante.
fn below(control: AnyElement) -> AnyElement {
    div().pb(px(14.0)).child(control).into_any_element()
}

fn words_of(entry: &WideSettingEntry) -> (SharedString, SharedString) {
    (
        text_of(&entry.label.ns, &entry.label.key).into(),
        text_of(&entry.description.ns, &entry.description.key).into(),
    )
}

impl SettingsPage {
    /// La ligne d'un réglage ; `None` : l'état de l'appareil la retire. `found` : dans les résultats d'une
    /// recherche, où aucun titre de panneau ne parle pour elle.
    pub(super) fn row(
        &self,
        entry: &WideSettingEntry,
        panel_scope: Option<&str>,
        found: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<SettingRow> {
        let id = entry.id.as_str();
        let (label, description) = words_of(entry);
        let mut row = SettingRow {
            id: entry.id.clone(),
            label,
            description,
            scope: entry.scope.clone().filter(|scope| Some(scope.as_str()) != panel_scope),
            ..SettingRow::default()
        };
        match id {
            // Trouvé par la recherche, un grand panneau s'ouvre dans sa rubrique.
            _ if found && OWN_PANEL.contains(&id) => row.trailing = Some(self.open_button(id)),
            "playbackMode" => {
                let (said, choice) = self.playback_mode(cx)?;
                (row.description, row.trailing) = (said.into(), Some(choice));
            }
            "skipPassages" => (row.control, row.bare) = (self.skip_passages(cx), !found),
            "upNext" => (row.trailing, row.control) = (self.up_next_toggle(cx), self.up_next(cx)),
            "stillWatching" => {
                (row.trailing, row.control) = (self.still_watching_toggle(cx), self.still_watching_panel(cx));
            }
            "dataSaver" => {
                let (said, choice) = self.data_saver(cx);
                (row.description, row.trailing) = (said.into(), Some(choice));
            }
            "interfaceLanguage" => {
                row.trailing = Some(super::language::shared(cx).into_any_element());
                if !found {
                    row.label = t!("mueSettings:languages.menus").into();
                }
            }
            "theme" => {
                row.trailing = Some(super::appearance::mode_choice(cx));
                row.label = t!("mueSettings:theme.mode").into();
            }
            "cardDensity" => {
                // Les mots du catalogue sont ceux du web, où seules les rangées de l'accueil la suivent.
                row.description = t!("mueSettings:entries.cardDensity.description").into();
                row.trailing = self.card_density(cx);
                row.control = (!found).then(|| below(self.card_size_preview(window)));
            }
            "liquidGlass" => row.trailing = Some(self.liquid_glass(cx)),
            "colorRibbon" => row.trailing = Some(self.color_ribbon()),
            "bootIntro" => row.trailing = Some(self.boot_intro(cx)),
            "bootSound" => row.trailing = Some(self.boot_sound(cx)?),
            "animations" => row.trailing = Some(self.animations()),
            "octaveStartup" => row.trailing = Some(super::octave_startup::startup_choice(cx)),
            "octaveAppearance" => {
                (row.trailing, row.control) = (Some(self.octave_theme(cx)), Some(self.octave_appearance(cx)));
            }
            "heroSource" => (row.control, row.bare) = (self.hero_source(cx), !found),
            "homeRows" => (row.control, row.bare) = (self.home_rows(cx), !found),
            "cardOpen" => row.trailing = Some(self.card_open(cx)),
            "trailerPreviews" => row.trailing = Some(self.trailer_previews(cx)),
            // Le délai n'existe que les aperçus allumés.
            "trailerPreviewDelay" => {
                row.trailing = super::device_rows::previews_on(cx).then(|| self.trailer_delay(cx));
                row.trailing.as_ref()?;
            }
            "recoBalance" => row.control = self.reco_balance(cx).map(below),
            "recoReset" => row.trailing = Some(self.reco_reset()),
            _ if super::reco_rows::reco_key(id).is_some() => row.trailing = self.reco_toggle(id, cx),
            "familyPin" => {
                let (state, button) = super::own_pin_line::own_pin_line(cx.entity().downgrade(), self.own_has_pin(cx)?);
                (row.label, row.trailing) = (state.into(), Some(button));
            }
            "askAtLaunch" => (row.description, row.trailing) = self.ask_at_launch(cx),
            "familyLeave" => {
                let control = match &self.docs.direct_family {
                    Some(pane) => super::family_direct::DirectFamilyPane::exit(pane, cx),
                    None => self.leave_control(cx),
                };
                row.control = Some(below(control?));
            }
            "password" => (row.trailing, row.control) = self.password_row(cx),
            "pairedDevices" => (row.control, row.bare) = (self.paired_devices(cx), !found),
            "linkedAccounts" => (row.control, row.bare) = (self.linked_accounts(cx), !found),
            "changeServer" => row.trailing = Some(self.change_server_button()),
            "clearCache" => row.trailing = Some(self.clear_cache_button(cx)),
            "deleteAccount" => row.trailing = Some(self.delete_account_button(cx)),
            // Le geste et sa fenêtre sont à la coquille : pas de ligne quand elle ne l'offre pas.
            "signOut" if !bar::available(BarAction::SignOut, cx) => return None,
            "signOut" => row.trailing = Some(self.sign_out_button()),
            // Les mises à jour du bureau, le mode performances : leur fente est vide là où le choix n'est pas offert.
            "appUpdateQuiet" | "appUpdateBeta" | "performanceMode" => {
                row.trailing = Some(settings_slot::render(&format!("{id}.trailing"), window, cx)?);
                row.control = settings_slot::render(id, window, cx).map(below);
            }
            // Une ligne dont une AUTRE zone sait le contrôle : `<id>` dessous, `<id>.trailing` à droite.
            _ => {
                // La phrase d'une autre zone prolonge celle de la ligne.
                row.control = settings_slot::render(id, window, cx).map(|slot| {
                    let close = if id == "hardwareDecoding" { px(-10.0) } else { px(0.0) };
                    div().mt(close).child(below(slot)).into_any_element()
                });
                row.trailing = settings_slot::render(&format!("{id}.trailing"), window, cx);
            }
        }
        // Sans titre ni contrôle (pas encore lu, ou refusé à cette session), il n'y a rien à montrer.
        (!row.bare || row.control.is_some()).then_some(row)
    }

    /// « Ouvrir » : la rubrique d'un grand panneau trouvé par la recherche.
    fn open_button(&self, id: &str) -> AnyElement {
        let section = match id {
            "libraryTracks" => "languages",
            "familyProfiles" => "family",
            _ => "appearance",
        };
        Button::new(format!("settings.open.{id}"), t!("mueSettings:open"))
            .size(ButtonSize::Small)
            .on_click(move |_, _, cx| route::replace(format!("/settings/{section}"), cx))
            .into_any_element()
    }

    /// Les panneaux de la rubrique ouverte.
    pub(super) fn panels(
        &self,
        sections: &[Section],
        selected: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> gpui::Div {
        let panels = sections
            .iter()
            .filter(|section| section.id == selected)
            .flat_map(|section| &section.panels);
        let mut body = div();
        for panel in panels {
            body = body.children(self.panel(panel, window, cx));
        }
        body
    }

    fn panel(&self, panel: &Panel, window: &mut Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        match panel.entries[0].id.as_str() {
            "colorTheme" => return Some(super::theme_panel::theme_panel(self.narrow, window)),
            "filmColors" => return Some(self.film_panel(cx)),
            "libraryTracks" => return Some(self.tracks.clone().into_any_element()),
            "familyProfiles" => return self.family_panel(window, cx),
            _ => {}
        }
        // La portée commune : toutes les lignes la partagent.
        let mut scopes: Vec<&str> = panel
            .entries
            .iter()
            .filter_map(|entry| entry.scope.as_deref())
            .collect();
        scopes.dedup();
        let only = (scopes.len() == 1).then(|| scopes[0]);
        let rare = |entry: &&WideSettingEntry| entry.advanced == Some(true) && !FLAT.contains(&entry.id.as_str());
        let (folded, plain): (Vec<_>, Vec<_>) = panel.entries.iter().partition(rare);
        let rows: Vec<SettingRow> = plain
            .into_iter()
            .filter_map(|entry| self.row(entry, only, false, window, cx))
            .collect();
        let fold = (!folded.is_empty()).then(|| {
            let names: Vec<String> = folded.iter().map(|entry| words_of(entry).0.to_string()).collect();
            let key = panel.id.clone();
            Fold {
                open: self.open_folds.contains(&key),
                summary: t!("settingsWeb:advanced.summary", list = names.join(", ")).into(),
                rows: folded
                    .into_iter()
                    .filter_map(|entry| self.row(entry, only, false, window, cx))
                    .collect(),
                on_toggle: self.fold_click(key, cx),
            }
        });
        if rows.is_empty() && fold.is_none() {
            return None;
        }
        let lead = (panel.id == "player").then(|| self.passages_preview()).flatten();
        let title = text_of(&panel.title.ns, &panel.title.key);
        Some(group(&panel.id, title.into(), only, lead, rows, fold).into_any_element())
    }
}
