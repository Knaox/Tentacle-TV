//! La PAGE des réglages : ce que le moteur dit exister ici (`accounts/settingsHere`), la rubrique
//! de l'adresse, la recherche. 1440 × 900 : colonne de 1152 au plus (32 de marge), rail de 240 FIXE
//! (le `sticky` du web), 24 d'écart, contenu de 824 ; titre `text-[1.875rem] font-[650] leading-[1.15]`.
use std::collections::BTreeMap;

use gpui::{
    Context, Entity, IntoElement, ParentElement, Render, ScrollHandle, Styled, Subscription, Window, div, prelude::*,
    px,
};
use tentacle_client::{SettingsHere, WideSettingsSearchHit};
use tentacle_gpui_kit::components::{InputEvent, InputState, loading_state};
use tentacle_gpui_kit::engine::{Loadable, QueryKey, Resource};
use tentacle_gpui_kit::theme::{self, TextScale};
use tentacle_gpui_kit::{Icon, i18n, icon, page, route, session, t};

use super::catalog::{facts, facts_key, here};
use super::rail::{RailSection, rail};
use crate::auth::AuthField;
use crate::text::tracked_title;

const FRESH: std::time::Duration = std::time::Duration::from_secs(30);
const RAIL_WIDTH: f32 = 240.0;
const SCROLLBAR: f32 = page::SCROLLBAR_WIDTH; // la gouttière (à la coquille) : la page = la fenêtre moins 8
const TITLE: TextScale = TextScale {
    size: px(30.0),
    line_height: px(34.5),
    weight: Some(theme::WEIGHT_650),
    display: true,
    tracking_em: -0.02,
};

pub(super) fn text_of(ns: &str, key: &str) -> String {
    i18n::tr(&format!("{ns}:{key}"))
}

/// Le compte de la session (son identifiant) : ce que la page a demandé pour lui.
fn account_of(cx: &gpui::App) -> Option<String> {
    session::view(cx).map(|view| view.user_id)
}

pub struct SettingsPage {
    section: Option<String>,
    account: Option<String>,
    pub(super) here: Resource<SettingsHere>,
    pub(super) query: Entity<InputState>,
    pub(super) hits: Resource<Vec<WideSettingsSearchHit>>,
    /// Les documents du compte que les lignes règlent (`docs.rs`).
    pub(super) docs: super::docs::Docs,
    /// Langues › pistes par bibliothèque (sa vue : son brouillon, ses menus).
    pub(super) tracks: Entity<super::library_tracks::LibraryTracks>,
    /// Compte et sécurité › « Mot de passe » (ses champs).
    pub(super) password: Entity<super::password::PasswordForm>,
    /// Le réveil de la fenêtre quand le catalogue arrive (`wake.rs`).
    _wake: gpui::Task<()>,
    scroll: ScrollHandle,
    _subscriptions: [Subscription; 3],
    /// « Je comprends… » cochée avant « Dissoudre la famille ».
    pub(super) dissolve_understood: bool,
    /// Les replis « Avancé » ouverts (par groupe).
    pub(super) open_folds: std::collections::BTreeSet<String>,
    pub(super) custom_mode: super::up_next::CustomMode,
    /// Les bascules du droit de chaque profil de la Famille (son glissement rejoue).
    pub(super) right_flips: BTreeMap<String, usize>,
    /// Les bascules de chaque interrupteur (son glissement rejoue).
    pub(super) flips: BTreeMap<&'static str, usize>,
    /// Le numéro de la dernière retouche des réglages de lecture (seule la dernière s'écrit).
    pub(super) playback_writes: u64,
    /// « Gestion verrouillée » (séance d'un profil) : son code, son refus, l'attente.
    pub(super) manage_pin: crate::auth::Secret,
    pub(super) manage_error: Option<String>,
    pub(super) manage_busy: bool,
}

impl SettingsPage {
    pub fn new(section: Option<String>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        // « Changer la photo » (menu du compte) : `/settings/security#photo` ouvre la galerie ;
        // `#photo-invite` : l'invitation unique.
        let anchor = route::current(cx).hash;
        if let Some(mode) = match anchor.as_str() {
            "photo" => Some(crate::avatars::GalleryMode::Change),
            "photo-invite" => Some(crate::avatars::GalleryMode::Invite),
            _ => None,
        } {
            cx.defer(move |cx| crate::avatars::open(mode, cx));
        }
        let facts = facts(
            crate::profiles::offer::current(cx).as_ref(),
            tentacle_gpui_kit::glass::setting::setting_on(cx),
        );
        let query = cx.new(|cx| InputState::new(window, cx).placeholder(t!("settingsWeb:search.placeholder")));
        let subscriptions = [
            cx.subscribe(&query, |page, _, event: &InputEvent, cx| {
                if matches!(event, InputEvent::Change) {
                    page.search(cx);
                }
            }),
            // Le compte change (profil) : ce qui existe ici aussi. Une simple notification de la
            // session (le même compte) ne redemande rien : elle couperait la demande en cours.
            session::observe(cx, |page, cx| {
                let account = account_of(cx);
                if page.account != account {
                    page.account = account;
                    page.refresh_here(cx);
                }
            }),
            // « Changer de profil », « Qui regarde ? » à l'ouverture : ce que l'offre dit change.
            crate::profiles::offer::observe(cx, |page, cx| page.refresh_here(cx)),
        ];
        Self {
            section,
            account: account_of(cx),
            here: Resource::cached(
                cx,
                QueryKey::new("settings.here", &facts_key(&facts)),
                FRESH,
                |page| &mut page.here,
                move |client| here(client, facts),
            ),
            query,
            hits: Resource::idle(),
            docs: super::docs::Docs::load(cx),
            tracks: cx.new(super::library_tracks::LibraryTracks::new),
            password: super::password::password_form(window, cx),
            flips: BTreeMap::new(),
            playback_writes: 0,
            manage_pin: crate::auth::Secret::new(window, cx),
            manage_error: None,
            manage_busy: false,
            right_flips: BTreeMap::new(),
            open_folds: Default::default(),
            custom_mode: Default::default(),
            dissolve_understood: false,
            _wake: crate::wake::wake_when(cx, |page: &Self| !page.here.is_loading()),
            scroll: page::scroll(cx),
            _subscriptions: subscriptions,
        }
    }

    pub(super) fn typed(&self, cx: &Context<Self>) -> String {
        self.query.read(cx).value().trim().to_owned()
    }
}

impl Render for SettingsPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = theme::palette();
        let here = match self.here.state() {
            Loadable::Ready(here) => here.clone(),
            Loadable::Loading => {
                return div()
                    .size_full()
                    .pt(theme::TOPNAV_HEIGHT)
                    .child(loading_state())
                    .into_any_element();
            }
            Loadable::Failed(refused) => {
                let refused = refused.clone();
                return div()
                    .size_full()
                    .pt(theme::TOPNAV_HEIGHT)
                    .child(tentacle_gpui_kit::components::error_state(t!("common:error"), &refused))
                    .into_any_element();
            }
        };
        self.follow_custom_mode();
        // Une ancienne adresse mène à sa remplaçante ; `/settings` à la première rubrique.
        let wanted = self.section.clone();
        if let Some(target) = wanted.as_ref().and_then(|id| here.legacy_paths.get(id)) {
            let path = target.split('#').next().unwrap_or(target).to_owned();
            cx.defer(move |cx| route::replace(path, cx));
            return div().into_any_element();
        }
        let known = wanted.filter(|id| here.view.sections.iter().any(|section| &section.id == id));
        let Some(selected) = known else {
            // Sans session, la garde mène à la connexion (un repli croisé figeait la transition).
            if session::view(cx).is_some() {
                let first = format!("/settings/{}", here.view.first);
                cx.defer(move |cx| route::replace(first, cx));
            }
            return div().into_any_element();
        };
        let query = self.typed(cx);
        let searching = !query.is_empty();
        let sections: Vec<RailSection> = here
            .view
            .sections
            .iter()
            .map(|section| RailSection {
                id: section.id.clone(),
                label: i18n::tr(&format!("settingsWeb:sections.{}.label", section.id)).into(),
                group: here
                    .rail_groups
                    .get(&section.id)
                    .map(|group| i18n::tr(&format!("settingsWeb:rail.{group}")))
                    .unwrap_or_default()
                    .into(),
            })
            .collect();
        let (title, description) = if searching {
            (t!("settingsWeb:search.title", query = query), None)
        } else {
            (
                i18n::tr(&format!("settingsWeb:sections.{selected}.label")),
                Some(i18n::tr(&format!("settingsWeb:sections.{selected}.intro"))),
            )
        };
        let viewport = window.viewport_size();
        let frame = (viewport.width - px(SCROLLBAR)).min(px(1152.0));
        let left = (viewport.width - px(SCROLLBAR) - frame) / 2.0 + px(32.0);
        let top = theme::TOPNAV_HEIGHT + px(24.0);
        let content_width = frame - px(64.0) - px(RAIL_WIDTH) - px(24.0);
        let body = if searching {
            self.results(&here, &query, window, cx)
        } else {
            self.groups(&here, &selected, window, cx)
        };
        let search_field = AuthField::search(&self.query, "settings-search");
        let rail_column = div()
            .absolute()
            .left(left)
            .top(top)
            .w(px(RAIL_WIDTH))
            // Verre allumé : la plaque de `useGlassSidebar` derrière la recherche ET les rubriques.
            .child(tentacle_gpui_kit::components::glass_rail::plate(
                div().child(div().mb(px(16.0)).child(search_field)).child(rail(
                    &sections,
                    Some(selected.as_str()),
                    |id| Box::new(move |_, _, cx| route::replace(format!("/settings/{id}"), cx)),
                    window,
                )),
            ));
        // `BackButton` : `.icon-btn.btn-soft` (40, `--fill-soft`, flèche de 20).
        let back = div()
            .id("settings.back")
            .relative()
            .children(tentacle_gpui_kit::bench::probe("settings.back"))
            .size(px(40.0))
            .flex()
            .items_center()
            .justify_center()
            .rounded(theme::RADIUS_PILL)
            .bg(p.fill_soft)
            .cursor_pointer()
            .hover(|style| style.bg(p.fill_strong))
            .child(icon(Icon::ArrowLeft, px(20.0), p.text_primary))
            .on_click(cx.listener(move |page, _, window, cx| {
                // Une recherche en cours : Retour la referme.
                if !page.typed(cx).is_empty() {
                    page.query.update(cx, |state, cx| state.set_value("", window, cx));
                } else if !route::back(cx) {
                    route::replace("/", cx);
                }
            }));
        let header = div()
            .mb(px(28.0))
            .flex()
            .items_start()
            .gap(px(12.0))
            .child(div().ml(px(-4.0)).flex_none().child(back))
            .child(
                div()
                    .min_w_0()
                    .pt(px(2.0))
                    .child(tracked_title(
                        title,
                        TITLE,
                        p.text_primary,
                        content_width - px(60.0),
                        window,
                    ))
                    .children(description.map(|description| {
                        div()
                            .mt(px(6.0))
                            // `max-w-[60ch]` à 14 px.
                            .max_w(px(538.0))
                            .text_size(px(14.0))
                            .line_height(px(22.75))
                            .text_color(p.text_secondary)
                            .child(description)
                    })),
            );
        div()
            .size_full()
            .relative()
            .child(
                div()
                    .id("settings-scroll")
                    .size_full()
                    .overflow_y_scroll()
                    .track_scroll(&self.scroll)
                    .child(
                        div()
                            .pt(top)
                            .pb(px(64.0))
                            .pl(left + px(RAIL_WIDTH) + px(24.0))
                            .child(div().w(content_width).child(header).child(body)),
                    ),
            )
            .child(rail_column)
            .into_any_element()
    }
}
