//! « Contrôle parental de … » (`GuestParentalDialog.tsx`, serveur 1.30.0) : la note maximale, les
//! types bloqués sans note, les étiquettes bloquées, les plages horaires d'un INVITÉ (le propriétaire,
//! un parent ou son créateur) ou d'un MEMBRE mineur (le propriétaire ou un parent). On compose, puis
//! « Enregistrer » envoie tout d'un coup ; le serveur l'écrit dans la politique Jellyfin du profil,
//! jamais plus large que son plafond. Le pied dit ce qui sera EN VIGUEUR (la règle du serveur
//! rejouée par le moteur). Un membre : « Retirer le contrôle » rend la politique de l'administrateur.
//!
//! ⚠️ NON ÉPROUVÉ — à éprouver par Damien : aucune écriture n'est permise ici sur sa vraie famille.
mod fields;
mod schedules;
mod tags;

use std::collections::BTreeMap;

use gpui::{AppContext, Context, Entity, WeakEntity};
use serde_json::{Value, json};
use tentacle_client::{
    AccessScheduleDto, FamilyAnswer, FamilyIntent, FamilyServerAnswer, FamilyServerIntent, GuestParentalCeiling,
    GuestParentalControls, ParentalRating, guest_parental_none, parental_model,
};
use tentacle_gpui_kit::components::{InputEvent, InputState, modal, toast};
use tentacle_gpui_kit::{engine, t};

use super::page::SettingsPage;

mod view;

/// La table des notes, les types non classés et les étiquettes connues (`parentalOptions`).
pub(super) struct Options {
    ratings: Vec<ParentalRating>,
    unrated: Vec<String>,
    known_tags: Vec<String>,
}

pub struct ParentalDialog {
    page: WeakEntity<SettingsPage>,
    user_id: String,
    name: String,
    creator: String,
    member: bool,
    initial: GuestParentalControls,
    draft: GuestParentalControls,
    ceiling: Option<GuestParentalCeiling>,
    /// `None` tant qu'elles se lisent ; `Some(None)` : la lecture a échoué.
    options: Option<Option<Options>>,
    tag_input: Entity<InputState>,
    schedule: AccessScheduleDto,
    pending: bool,
}

fn call(name: &str, user_id: Option<&str>, body: Option<Value>) -> FamilyIntent {
    let params = user_id
        .map(|id| BTreeMap::from([("userId".to_owned(), id.to_owned())]))
        .unwrap_or_default();
    FamilyIntent::Server(Box::new(FamilyServerIntent::ServerCall {
        name: name.to_owned(),
        params,
        query: BTreeMap::new(),
        body,
    }))
}

fn strings(value: &Value) -> Vec<String> {
    value
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|entry| entry.as_str().map(str::to_owned))
        .collect()
}

/// La valeur VOULUE lue dans le profil (`guestParentalOf`) : un champ absent vaut « rien ».
fn wanted_of(profile: &Value) -> GuestParentalControls {
    let mut controls = guest_parental_none();
    let parental = &profile["parental"];
    if parental.is_object() {
        controls.max_parental_rating = parental["maxParentalRating"].as_i64();
        controls.max_parental_sub_rating = parental["maxParentalSubRating"].as_i64();
        controls.block_unrated_items = strings(&parental["blockUnratedItems"]);
        controls.blocked_tags = strings(&parental["blockedTags"]);
        controls.access_schedules = serde_json::from_value(parental["accessSchedules"].clone()).unwrap_or_default();
    }
    controls
}

impl ParentalDialog {
    /// `profile` : la ligne de la famille ; `creator` : le nom de son créateur (« jamais au-delà »).
    pub fn open(page: WeakEntity<SettingsPage>, profile: &Value, creator: String, member: bool, cx: &mut gpui::App) {
        let user_id = profile["userId"].as_str().unwrap_or_default().to_owned();
        let name = profile["name"].as_str().unwrap_or_default().to_owned();
        let initial = wanted_of(profile);
        let ceiling: Option<GuestParentalCeiling> = serde_json::from_value(profile["parentalCeiling"].clone()).ok();
        modal::open(cx, 520.0, move |window, cx| {
            cx.new(|cx| {
                let tag_input =
                    cx.new(|cx| InputState::new(window, cx).placeholder(t!("userRights:parental.tagPlaceholder")));
                cx.subscribe_in(
                    &tag_input,
                    window,
                    |dialog: &mut Self, _, event: &InputEvent, window, cx| match event {
                        InputEvent::PressEnter { .. } => dialog.add_typed_tag(window, cx),
                        InputEvent::Change => cx.notify(),
                        _ => {}
                    },
                )
                .detach();
                let client = engine::client(cx);
                cx.spawn(async move |dialog, cx| {
                    let read = client.ask(call("parentalOptions", None, None)).await;
                    let _ = dialog.update(cx, |dialog: &mut Self, cx| {
                        dialog.options = Some(match read {
                            Ok(FamilyAnswer::Server(FamilyServerAnswer::ServerCall(value))) => Some(Options {
                                ratings: serde_json::from_value(value["parentalRatings"].clone()).unwrap_or_default(),
                                unrated: strings(&value["unratedItemTypes"]),
                                known_tags: strings(&value["knownTags"]),
                            }),
                            _ => None,
                        });
                        cx.notify();
                    });
                })
                .detach();
                Self {
                    page,
                    user_id,
                    name,
                    creator,
                    member,
                    draft: initial.clone(),
                    initial,
                    ceiling,
                    options: None,
                    tag_input,
                    schedule: AccessScheduleDto {
                        day_of_week: "Everyday".to_owned(),
                        start_hour: 8.0,
                        end_hour: 21.0,
                    },
                    pending: false,
                }
            })
            .into()
        });
    }

    fn ratings(&self) -> &[ParentalRating] {
        self.options
            .as_ref()
            .and_then(Option::as_ref)
            .map(|options| options.ratings.as_slice())
            .unwrap_or(&[])
    }

    fn add_typed_tag(&mut self, window: &mut gpui::Window, cx: &mut Context<Self>) {
        let typed = self.tag_input.read(cx).value().to_string();
        let next = parental_model::add_tag(&self.draft.blocked_tags, &typed);
        if next.len() > self.draft.blocked_tags.len() {
            self.draft.blocked_tags = next;
            self.tag_input.update(cx, |state, cx| state.set_value("", window, cx));
        }
        cx.notify();
    }

    /// Envoie `parental` ; `done` : l'avis du succès.
    fn send(&mut self, parental: GuestParentalControls, done: String, cx: &mut Context<Self>) {
        if self.pending {
            return;
        }
        self.pending = true;
        cx.notify();
        let route = if self.member {
            "setMemberParental"
        } else {
            "setGuestParental"
        };
        let client = engine::client(cx);
        let user_id = self.user_id.clone();
        let body = serde_json::to_value(&parental).unwrap_or_else(|_| json!({}));
        cx.spawn(async move |dialog, cx| {
            let answer = client.ask(call(route, Some(&user_id), Some(body))).await;
            let _ = dialog.update(cx, |dialog, cx| {
                dialog.pending = false;
                match answer {
                    Ok(_) => {
                        toast::show(cx, done);
                        modal::close(cx);
                        dialog.page.update(cx, |page, cx| page.reload_family(cx)).ok();
                    }
                    Err(refused) => toast::failed(cx, super::own_pin::refusal_text(&refused.code)),
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn save(&mut self, cx: &mut Context<Self>) {
        if self.draft == self.initial {
            modal::close(cx);
            return;
        }
        self.send(self.draft.clone(), t!("familyWeb:parental.saved"), cx);
    }

    fn remove(&mut self, cx: &mut Context<Self>) {
        let done = t!("familyWeb:parental.removed", name = self.name.clone());
        self.send(guest_parental_none(), done, cx);
    }
}
