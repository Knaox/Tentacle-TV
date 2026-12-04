//! Admin › Famille (`AdminUsers section="family"`, carte « Famille ») : qui peut créer une famille,
//! des invités, et si les invités peuvent demander — un choix segmenté (Personne · Autorisés ·
//! Tout le monde) ou un interrupteur, dit par le moteur (`admin.familySettings`) ; les profils par
//! famille, au plus (`family.profilesLimit`, D-37 : `limit.rs`) ; « Qui regarde ? » à l'ouverture,
//! par plateforme (`family.launchPlatforms` : `launch.rs`).
mod compose;
mod compose_row;
mod families;
mod families_card;
mod launch;
mod limit;

use std::collections::HashSet;

use gpui::{
    AnyView, App, AppContext, Context, Div, Entity, FontWeight, IntoElement, ParentElement, Render, Styled, Window,
    div, px,
};
use tentacle_client::{
    AdminAnswer, AdminFamilyAccessRow, AdminFamilyFeature, AdminFamilyLevel, AdminFamilySettings, AdminIntent,
};
use tentacle_gpui_kit::components::Segmented;
use tentacle_gpui_kit::{bench, engine, t, theme};

use crate::kit::{self, Header};
use crate::switch::switch;

pub struct FamilyPage {
    settings: Option<AdminFamilySettings>,
    failed: Option<&'static str>,
    busy: bool,
    moved: HashSet<&'static str>,
    /// « Qui regarde ? » à l'ouverture : le brouillon, et l'état de son enregistrement.
    launch_draft: Option<launch::LaunchDraft>,
    launch_pending: bool,
    launch_saved: bool,
    /// « Familles du serveur » (`family.adminFamilies`) : sa propre vue.
    families: Entity<families::FamiliesSection>,
}

pub fn page(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|cx| {
        let mut page = FamilyPage {
            settings: None,
            failed: None,
            busy: false,
            moved: HashSet::new(),
            launch_draft: None,
            launch_pending: false,
            launch_saved: false,
            families: families::FamiliesSection::create(cx),
        };
        page.send(AdminIntent::FamilySettings, "familyWeb:admin.loadError", cx);
        page
    })
    .into()
}

fn feature_key(feature: AdminFamilyFeature) -> &'static str {
    match feature {
        AdminFamilyFeature::Families => "families",
        AdminFamilyFeature::Guests => "guests",
        AdminFamilyFeature::GuestRequests => "guestRequests",
    }
}

/// `max-w-[65ch]` d'un texte de 13 (Figtree : 541,5 dans la référence).
const NOTE_MAX: f32 = 541.5;

fn level_of(key: &str) -> Option<AdminFamilyLevel> {
    [
        AdminFamilyLevel::Off,
        AdminFamilyLevel::Allowed,
        AdminFamilyLevel::Everyone,
    ]
    .into_iter()
    .find(|level| level_key(*level) == key)
}

fn level_key(level: AdminFamilyLevel) -> &'static str {
    match level {
        AdminFamilyLevel::Off => "off",
        AdminFamilyLevel::Allowed => "allowed",
        AdminFamilyLevel::Everyone => "everyone",
    }
}

impl FamilyPage {
    pub(super) fn send(&mut self, intent: AdminIntent, failure: &'static str, cx: &mut Context<Self>) {
        self.busy = true;
        let client = engine::client(cx);
        cx.spawn(async move |page, cx| {
            let answer = client.ask(intent).await;
            let _ = page.update(cx, |page, cx| {
                page.busy = false;
                match answer {
                    Ok(
                        AdminAnswer::FamilySettings(next)
                        | AdminAnswer::FamilyAccessSet(next)
                        | AdminAnswer::FamilyLaunchSet(next)
                        | AdminAnswer::FamilyMaxProfilesSet(next),
                    ) => {
                        page.failed = None;
                        // Le brouillon repart de la réponse après SON enregistrement (ou à l'arrivée),
                        // jamais après un autre geste de la page.
                        let saved = page.launch_pending;
                        page.launch_pending = false;
                        if saved || page.launch_draft.is_none() {
                            page.launch_draft = next.launch.as_ref().map(launch::LaunchDraft::of);
                        }
                        page.launch_saved = saved;
                        page.settings = Some(next);
                    }
                    _ => page.failed = Some(failure),
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn set_level(&mut self, feature: AdminFamilyFeature, level: AdminFamilyLevel, cx: &mut Context<Self>) {
        if self.busy {
            return;
        }
        self.moved.insert(feature_key(feature));
        self.send(
            AdminIntent::FamilyAccessSet { feature, level },
            "familyWeb:admin.saveError",
            cx,
        );
        cx.notify();
    }

    fn row(&self, row: &AdminFamilyAccessRow, guests_need_families: bool, cx: &mut Context<Self>) -> Div {
        let p = theme::palette();
        let name = feature_key(row.feature);
        let feature = row.feature;
        // `FamilyAccessRow` : le nom (14/20 demi-gras), l'aide (`mt-1 max-w-[65ch]`, 13 relaxed,
        // tertiaire), le segmenté (`mt-3`) puis son détail (`mt-2`, 12 relaxed, secondaire).
        let mut block = div().flex().flex_col().child(
            div()
                .text_size(px(14.0))
                .line_height(px(20.0))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(p.text_primary)
                .child(t!(&format!("familyWeb:admin.{name}"))),
        );
        let note = |key: String| {
            div()
                .max_w(px(NOTE_MAX))
                .text_size(px(13.0))
                .line_height(px(21.125))
                .text_color(p.text_tertiary)
                .child(t!(&key))
        };
        block = match row.level {
            Some(level) => {
                let page = cx.entity().downgrade();
                let mut segments = Segmented::new(gpui::ElementId::Name(format!("family-{name}").into()))
                    .selected(level_key(level))
                    .on_select(move |key, _, cx| {
                        let Some(option) = level_of(key) else { return };
                        let _ = page.update(cx, |page, cx| page.set_level(feature, option, cx));
                    });
                for option in [
                    AdminFamilyLevel::Off,
                    AdminFamilyLevel::Allowed,
                    AdminFamilyLevel::Everyone,
                ] {
                    let label = t!(&format!("familyWeb:admin.{name}Level_{}", level_key(option)));
                    segments = segments.option(level_key(option), label);
                }
                block
                    .child(div().mt(px(4.0)).child(note(format!("familyWeb:admin.{name}Access"))))
                    .child(div().mt(px(12.0)).flex().child(segments))
                    .child(
                        div()
                            .mt(px(8.0))
                            .text_size(px(12.0))
                            .line_height(px(19.5))
                            .text_color(p.text_secondary)
                            .child(t!(&format!("familyWeb:admin.{name}LevelDetail_{}", level_key(level)))),
                    )
            }
            None => {
                let on = row.on;
                block.child(
                    div()
                        .mt(px(4.0))
                        .flex()
                        .items_start()
                        .justify_between()
                        .gap(px(16.0))
                        .child(note(format!("familyWeb:admin.{name}Hint")))
                        .child(switch(
                            gpui::ElementId::Name(format!("family-switch-{name}").into()),
                            on,
                            self.busy,
                            self.moved.contains(name),
                            cx.listener(move |page, _, _, cx| {
                                page.set_level(
                                    feature,
                                    if on {
                                        AdminFamilyLevel::Off
                                    } else {
                                        AdminFamilyLevel::Allowed
                                    },
                                    cx,
                                )
                            }),
                        )),
                )
            }
        };
        if feature == AdminFamilyFeature::Guests && guests_need_families {
            block = block.child(
                div()
                    .mt(px(8.0))
                    .text_size(px(12.0))
                    .text_color(p.status_warning_fg)
                    .child(t!("familyWeb:admin.guestsNeedFamilies")),
            );
        }
        block
    }
}

impl Render for FamilyPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = theme::palette();
        let header = Header::new(t!("admin:familyTitle")).description(t!("admin:familyDescription"));
        let mut content = div()
            .px(px(20.0))
            .pb(px(20.0))
            .pt(px(16.0))
            .flex()
            .flex_col()
            .gap(px(24.0));
        match self.settings.clone() {
            None => {
                content = content.child(
                    div()
                        .text_size(px(14.0))
                        .text_color(p.text_tertiary)
                        .child(self.failed.map_or_else(|| t!("common:loading"), |key| t!(key))),
                );
            }
            Some(settings) => {
                for row in &settings.rows {
                    content = content.child(self.row(row, settings.guests_need_families, cx));
                }
                if let Some(limit) = settings.max_profiles {
                    content = content.child(self.limit_row(limit, cx));
                }
                if let Some(key) = self.failed {
                    content = content.child(div().text_size(px(14.0)).text_color(p.status_error_fg).child(t!(key)));
                }
            }
        }
        // `ScopeBadge scope="server"` à côté du titre, comme « Qui regarde ? » dessous.
        let section = kit::section_badged(
            t!("familyWeb:admin.title"),
            t!("familyWeb:admin.description"),
            kit::server_scope().into_any_element(),
        )
        .child(content);
        let launch = self
            .settings
            .as_ref()
            .and_then(|settings| settings.launch.clone())
            .map(|saved| self.launch_section(&saved, cx));
        div()
            .children(bench::probe("admin.family"))
            .child(header.render())
            .child(kit::body().child(section).children(launch).child(self.families.clone()))
    }
}
