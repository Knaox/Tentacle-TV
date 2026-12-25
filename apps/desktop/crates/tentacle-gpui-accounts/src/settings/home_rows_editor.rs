//! Accueil et découverte › « Rangées de l'accueil » (`HomeRowsEditor.tsx`) : une ligne par rangée
//! — la poignée, le titre (tertiaire si éteinte), ↑ ↓,
//! l'interrupteur. Chaque geste s'écrit aussitôt au compte (`accounts/homeRows`, « lire avant
//! d'écrire » au moteur) ; la réponse fait foi. L'ordre se change aussi au GLISSER-DÉPOSER (toute la
//! rangée se prend, `components::sortable` du kit) ; les flèches restent le chemin du clavier.
use gpui::{AnyElement, Context, SharedString, div, prelude::*, px};
use tentacle_client::{
    AccountsAnswer, AccountsIntent, Client, HomeRowDescriptor, HomeRowEntry, HomeRowsAnswer, HomeRowsIntent,
};
use tentacle_gpui_kit::components::sortable::{self, Sortable};
use tentacle_gpui_kit::components::{ButtonSize, IconButton, tip};
use tentacle_gpui_kit::engine::{self, Refused};
use tentacle_gpui_kit::{Icon, i18n, icon, theme};

use super::controls::toggle_switch;
use super::group::scope_badge;
use super::page::SettingsPage;
use super::setting_parts::leak_probe;

pub async fn read_home_rows(client: Client) -> Result<Vec<HomeRowEntry>, Refused> {
    match client
        .ask(AccountsIntent::HomeRows(HomeRowsIntent::HomeRowsEditor {
            lang: lang(),
        }))
        .await?
    {
        AccountsAnswer::HomeRows(HomeRowsAnswer::HomeRowsEditor(rows)) => Ok(rows),
        _ => Err(Refused::internal()),
    }
}

/// La langue des titres que les extensions donnent à leurs rangées.
fn lang() -> String {
    i18n::current_lang().code().to_owned()
}

/// Le titre d'une rangée (`labelFor`) : celui de son extension, sinon sa clé i18n et son paramètre (le nom d'une
/// bibliothèque).
fn label_of(row: &HomeRowEntry) -> String {
    if let Some(title) = &row.title {
        return title.clone();
    }
    match (&row.param_name, &row.param_value) {
        (Some(name), Some(value)) => i18n::tr_with(&row.label_key, &[(name.as_str(), value.clone())]),
        _ => i18n::tr(&row.label_key),
    }
}

impl SettingsPage {
    pub(super) fn home_rows(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let rows = self.docs.home_rows.get()?.clone();
        let p = theme::palette();
        let count = rows.len();
        let mut list = div();
        for (index, row) in rows.iter().enumerate() {
            let key = row.key.clone();
            let (up, down, flip, place) = (
                cx.entity().downgrade(),
                cx.entity().downgrade(),
                cx.entity().downgrade(),
                cx.entity().downgrade(),
            );
            let (key_up, key_down, key_flip) = (key.clone(), key.clone(), key.clone());
            let enabled = row.enabled;
            let line = div()
                .id(SharedString::from(format!("settings-home-row-{key}")))
                .flex()
                .items_center()
                .gap(px(12.0))
                .rounded(px(12.0))
                // Le liseré d'une cible de glisser, transparent au repos, pris sur la marge.
                .border(px(sortable::RING))
                .border_color(theme::hex_alpha(0, 0.0))
                .mx(px(-10.0))
                .px(px(10.0 - sortable::RING))
                .py(px(8.0 - sortable::RING))
                .child(
                    div()
                        .id(SharedString::from(format!("settings-home-row-grip-{key}")))
                        .cursor_grab()
                        .tooltip(tip(i18n::tr("preferences:persoRowsDragHint")))
                        .child(icon(Icon::DotsSixVertical, px(18.0), p.text_tertiary)),
                )
                .child(
                    div()
                        .min_w_0()
                        .flex_1()
                        .flex()
                        .items_center()
                        .gap(px(10.0))
                        .child(
                            div()
                                .min_w_0()
                                .truncate()
                                .text_size(px(15.0))
                                .line_height(px(22.0))
                                .font_weight(theme::WEIGHT_SEMIBOLD)
                                .text_color(if enabled { p.text_primary } else { p.text_tertiary })
                                .child(label_of(row)),
                        )
                        // Le panneau dit « Compte » ; celle que le serveur ne sait pas garder dit la sienne.
                        .children(row.on_device.then(|| scope_badge("device"))),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .child(
                            IconButton::new(leak_probe("homeRows.up", &key), Icon::CaretUp)
                                .size(ButtonSize::Small)
                                .disabled(index == 0)
                                .on_click(move |_, _, cx| {
                                    up.update(cx, |page, cx| page.move_home_row(&key_up, -1, cx)).ok();
                                }),
                        )
                        .child(
                            IconButton::new(leak_probe("homeRows.down", &key), Icon::CaretDown)
                                .size(ButtonSize::Small)
                                .disabled(index + 1 == count)
                                .on_click(move |_, _, cx| {
                                    down.update(cx, |page, cx| page.move_home_row(&key_down, 1, cx)).ok();
                                }),
                        ),
                )
                .child(toggle_switch(
                    leak_probe("homeRows.on", &key),
                    enabled,
                    0,
                    move |on, _, cx| {
                        let on = *on;
                        flip.update(cx, |page, cx| page.flip_home_row(&key_flip, on, cx)).ok();
                    },
                ));
            let item = Sortable::new("settings.homeRows", index, label_of(row));
            let on_move = move |from: usize, to: usize, _: &mut gpui::Window, cx: &mut gpui::App| {
                place.update(cx, |page, cx| page.drop_home_row(from, to, cx)).ok();
            };
            list = list.child(
                div()
                    .when(index > 0, |row| row.border_t_1().border_color(p.border_subtle))
                    .py(px(3.0))
                    .child(sortable::row(line, item, on_move, cx)),
            );
        }
        Some(list.into_any_element())
    }

    fn move_home_row(&mut self, key: &str, step: isize, cx: &mut Context<Self>) {
        let Some(mut rows) = self.docs.home_rows.get().cloned() else {
            return;
        };
        let Some(from) = rows.iter().position(|row| row.key == key) else {
            return;
        };
        let to = from as isize + step;
        if to < 0 || to as usize >= rows.len() {
            return;
        }
        rows.swap(from, to as usize);
        self.save_home_rows(rows, cx);
    }

    /// Le lâcher d'un glisser : la rangée prise va à la place de celle où on la pose (`moveRow`).
    fn drop_home_row(&mut self, from: usize, to: usize, cx: &mut Context<Self>) {
        let moved = self
            .docs
            .home_rows
            .get()
            .and_then(|rows| sortable::moved(rows, from, to));
        if let Some(rows) = moved {
            self.save_home_rows(rows, cx);
        }
    }

    fn flip_home_row(&mut self, key: &str, on: bool, cx: &mut Context<Self>) {
        let Some(mut rows) = self.docs.home_rows.get().cloned() else {
            return;
        };
        for row in rows.iter_mut().filter(|row| row.key == key) {
            row.enabled = on;
        }
        self.save_home_rows(rows, cx);
    }

    fn save_home_rows(&mut self, rows: Vec<HomeRowEntry>, cx: &mut Context<Self>) {
        let visible = rows
            .iter()
            .map(|row| HomeRowDescriptor {
                key: row.key.clone(),
                enabled: row.enabled,
            })
            .collect();
        self.docs.home_rows.set(rows);
        cx.notify();
        let client = engine::client(cx);
        cx.spawn(async move |page, cx| {
            let intent = AccountsIntent::HomeRows(HomeRowsIntent::HomeRowsSave { visible, lang: lang() });
            let kept = match client.ask(intent).await {
                Ok(AccountsAnswer::HomeRows(HomeRowsAnswer::HomeRowsSave(rows))) => Some(rows),
                _ => None,
            };
            let _ = page.update(cx, |page, cx| {
                if let Some(kept) = kept {
                    page.docs.home_rows.set(kept);
                }
                super::hero_rows::home_changed(cx);
                cx.notify();
            });
        })
        .detach();
    }
}
