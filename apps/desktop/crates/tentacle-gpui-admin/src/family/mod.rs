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
    AnyElement, AnyView, App, AppContext, Context, Div, Entity, IntoElement, ParentElement, Render, Styled, Window,
    div, px,
};
use tentacle_client::{
    AdminAnswer, AdminFamilyAccessRow, AdminFamilyFeature, AdminFamilyLevel, AdminFamilySettings, AdminIntent,
};
use tentacle_gpui_kit::components::Segmented;
use tentacle_gpui_kit::{bench, engine, t, theme};

use crate::kit::{self, Header};
use crate::pan;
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

    /// Une ligne : le droit, ce qu'il permet et ce que vaut son niveau, son choix à droite.
    fn row(&self, row: &AdminFamilyAccessRow, guests_need_families: bool, cx: &mut Context<Self>) -> Div {
        let name = feature_key(row.feature);
        let feature = row.feature;
        let title = t!(&format!("familyWeb:admin.{name}"));
        let (phrase, detail, control) = match row.level {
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
                (
                    t!(&format!("familyWeb:admin.{name}Access")),
                    Some(t!(&format!("familyWeb:admin.{name}LevelDetail_{}", level_key(level)))),
                    segments.into_any_element(),
                )
            }
            None => {
                let on = row.on;
                let toggle = switch(
                    gpui::ElementId::Name(format!("family-switch-{name}").into()),
                    on,
                    self.busy,
                    self.moved.contains(name),
                    cx.listener(move |page, _, _, cx| {
                        let level = if on {
                            AdminFamilyLevel::Off
                        } else {
                            AdminFamilyLevel::Allowed
                        };
                        page.set_level(feature, level, cx);
                    }),
                );
                (
                    t!(&format!("familyWeb:admin.{name}Hint")),
                    None,
                    toggle.into_any_element(),
                )
            }
        };
        let warned = feature == AdminFamilyFeature::Guests && guests_need_families;
        let body = div()
            .max_w(px(620.0))
            .child(pan::name(title))
            .child(pan::hint(phrase))
            .children(detail.map(|detail| pan::hint(detail).text_color(theme::palette().text_secondary)))
            .children(warned.then(|| {
                pan::hint(t!("familyWeb:admin.guestsNeedFamilies")).text_color(theme::palette().status_warning_fg)
            }));
        pan::line_with(None, body, Some(control))
    }
}

impl Render for FamilyPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = theme::palette();
        let header = Header::new(t!("admin:familyTitle")).description(t!("admin:familyDescription"));
        let mut rows: Vec<AnyElement> = Vec::new();
        match self.settings.clone() {
            None => {
                let said = self.failed.map_or_else(|| t!("common:loading"), |key| t!(key));
                rows.push(pan::hint(said).py(px(14.0)).into_any_element());
            }
            Some(settings) => {
                for row in &settings.rows {
                    rows.push(self.row(row, settings.guests_need_families, cx).into_any_element());
                }
                if let Some(limit) = settings.max_profiles {
                    rows.push(self.limit_row(limit, cx).into_any_element());
                }
                if let Some(key) = self.failed {
                    rows.push(
                        pan::hint(t!(key))
                            .py(px(14.0))
                            .text_color(p.status_error_fg)
                            .into_any_element(),
                    );
                }
            }
        }
        let section = pan::pan()
            .pb(px(10.0))
            .child(pan::pan_title(
                t!("familyWeb:admin.title"),
                Some(kit::server_scope().into_any_element()),
            ))
            .child(pan::hint(t!("familyWeb:admin.description")))
            .child(pan::lines(rows));
        let launch = self
            .settings
            .as_ref()
            .and_then(|settings| settings.launch.clone())
            .map(|saved| self.launch_section(&saved, cx));
        div()
            .relative()
            .children(bench::probe("admin.family"))
            .child(header.render(window))
            .child(kit::body().child(section).child(self.families.clone()).children(launch))
    }
}
