//! Admin › Famille › « Familles du serveur » (K-16/K-17, serveur 1.50.0, capacité
//! `family.adminFamilies`) : l'administrateur COMPOSE une famille — les comptes, le propriétaire,
//! le rôle de chacun —, la retouche ou la dissout. Aucune invitation : à leur prochaine connexion,
//! les membres voient « Qui regarde ? » et la proposition de poser leur code PIN. Le moteur lit les
//! réponses et porte les gestes (`AdminFamiliesIntent`) ; un serveur qui ne sait pas composer : pas
//! de section, sans erreur. La carte d'une famille : `families_card.rs` ; la fenêtre de
//! composition : `compose.rs`.
use gpui::{AppContext, Context, Entity, IntoElement, ParentElement, Render, SharedString, Styled, Window, div, px};
use tentacle_client::{AdminFamiliesAnswer, AdminFamiliesIntent, AdminFamiliesView, FamilyAnswer, FamilyIntent};
use tentacle_gpui_kit::components::{Button, ButtonSize, ButtonVariant};
use tentacle_gpui_kit::{bench, engine, t, theme};

use crate::kit;

pub struct FamiliesSection {
    /// `None` : pas encore lue ; `Some(None)` : le serveur ne sait pas composer une famille.
    pub(super) view: Option<Option<AdminFamiliesView>>,
    pub(super) error: Option<SharedString>,
    pub(super) busy: bool,
}

/// Un refus du serveur, en mots (`familyAdmin:error_*`) ; le compte en cause n'est pas nommé.
pub(super) fn refusal_text(code: &str) -> SharedString {
    let known = [
        "already_in_family",
        "already_member",
        "candidate_invalid",
        "full",
        "disabled",
        "guests_disabled",
        "member_parental_refused",
        "not_found",
        "owner_must_dissolve",
        "jellyfin_unavailable",
    ];
    let name = t!("familyAdmin:someone");
    match code.strip_prefix("family.").filter(|rest| known.contains(rest)) {
        Some(rest) => t!(&format!("familyAdmin:error_{rest}"), name = name),
        None => t!("familyAdmin:error_generic"),
    }
    .into()
}

pub(super) fn ask(intent: AdminFamiliesIntent) -> FamilyIntent {
    FamilyIntent::AdminFamilies(Box::new(intent))
}

impl FamiliesSection {
    pub fn create(cx: &mut gpui::App) -> Entity<Self> {
        cx.new(|cx| {
            let mut section = Self {
                view: None,
                error: None,
                busy: false,
            };
            section.act(AdminFamiliesIntent::AdminFamilies, cx);
            section
        })
    }

    /// Un geste (ou la lecture) : la liste que le moteur rend, ou le refus en mots.
    pub(super) fn act(&mut self, intent: AdminFamiliesIntent, cx: &mut Context<Self>) {
        if self.busy {
            return;
        }
        let reading = matches!(intent, AdminFamiliesIntent::AdminFamilies);
        self.busy = true;
        self.error = None;
        cx.notify();
        let client = engine::client(cx);
        cx.spawn(async move |section, cx| {
            let answer = client.ask(ask(intent)).await;
            let _ = section.update(cx, |section, cx| {
                section.busy = false;
                match answer {
                    Ok(FamilyAnswer::AdminFamilies(AdminFamiliesAnswer::AdminFamilies(view))) => {
                        section.view = Some(view.map(|view| *view));
                    }
                    Ok(FamilyAnswer::AdminFamilies(AdminFamiliesAnswer::AdminFamiliesChanged(view))) => {
                        section.view = Some(Some(*view));
                    }
                    Ok(_) => section.error = Some(t!("familyAdmin:error_generic").into()),
                    Err(_) if reading => section.error = Some(t!("familyAdmin:loadError").into()),
                    Err(refused) => {
                        // Une famille ou un membre disparu : la liste se relit (le refus reste dit).
                        if refused.code == "family.not_found" {
                            section.act(AdminFamiliesIntent::AdminFamilies, cx);
                        }
                        section.error = Some(refusal_text(&refused.code));
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    /// La fenêtre de composition (ou d'ajout) a abouti : la liste qu'elle a reçue.
    pub(super) fn show(&mut self, view: AdminFamiliesView, cx: &mut Context<Self>) {
        self.view = Some(Some(view));
        self.error = None;
        cx.notify();
    }
}

impl Render for FamiliesSection {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = theme::palette();
        // Le serveur ne sait pas composer (ou pas encore lu) : aucune trace.
        let Some(Some(view)) = self.view.clone() else {
            return div().children(self.error.clone().map(|error| {
                kit::section(Some(t!("familyAdmin:title")), None, false).child(
                    div()
                        .p(px(20.0))
                        .text_size(px(14.0))
                        .text_color(p.status_error_fg)
                        .child(error),
                )
            }));
        };
        let me = cx.entity().downgrade();
        let compose = Button::new("admin-families-compose", t!("familyAdmin:compose"))
            .variant(ButtonVariant::Solid)
            .size(ButtonSize::Small)
            .icon(tentacle_gpui_kit::Icon::UsersThree)
            .disabled(self.busy || !view.enabled)
            .on_click(move |_, _, cx| super::compose::open_compose(me.clone(), view_max(&me, cx), cx));
        let mut body = div()
            .px(px(20.0))
            .pb(px(20.0))
            .pt(px(16.0))
            .flex()
            .flex_col()
            .gap(px(12.0));
        if view.families.is_empty() {
            body = body.child(
                div()
                    .text_size(px(14.0))
                    .text_color(p.text_tertiary)
                    .child(t!("familyAdmin:empty")),
            );
        }
        for (index, family) in view.families.iter().enumerate() {
            body = body.child(self.card(index, family, &view, cx));
        }
        if let Some(error) = self.error.clone() {
            body = body.child(div().text_size(px(14.0)).text_color(p.status_error_fg).child(error));
        }
        let section = kit::section_with(
            Some(t!("familyAdmin:title")),
            Some(t!("familyAdmin:description")),
            false,
            Some(compose.into_any_element()),
        )
        .child(body);
        div().relative().children(bench::probe("admin.families")).child(section)
    }
}

/// La limite de profils en vigueur, lue dans la section.
fn view_max(section: &gpui::WeakEntity<FamiliesSection>, cx: &gpui::App) -> usize {
    section
        .upgrade()
        .and_then(|section| section.read(cx).view.clone().flatten())
        .map_or(6, |view| view.max_profiles)
}
