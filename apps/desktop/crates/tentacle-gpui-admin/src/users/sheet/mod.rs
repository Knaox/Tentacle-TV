//! La FICHE d'un compte (`UserSheet.tsx`) dans la feuille latérale (500) : l'en-tête (photo, nom,
//! pastilles, fermer), l'activité, les DROITS (`UserRightsPanel` : six rubriques de la politique
//! Jellyfin — compte, bibliothèques, contrôle parental, lecture, hors ligne, gestion —, puis la
//! Famille et la musique, que Tentacle garde), les appareils jumelés et leur révocation, et « Voir
//! en tant que » collé en bas. Tout vient du moteur (`admin.userSheet`, `admin.userRightsWrite`,
//! les routes d'administration de la Famille et d'Octave) : rien n'est gardé ici, la fiche montre
//! l'état RELU, et un refus se dit sous le réglage qui l'a provoqué.
mod bodies;
mod devices;
mod extras;
mod family;
mod numbers;
mod octave;
mod parental;
mod parts;
mod rights;
mod rows;
mod schedules;
mod tags;

pub(crate) use parts::confirm_impersonation;

use std::collections::HashSet;

use gpui::{
    App, AppContext, Context, Entity, InteractiveElement, IntoElement, ParentElement, Render,
    StatefulInteractiveElement, Styled, Window, div, px,
};
use serde_json::{Map, Value};
use tentacle_client::{
    AccessScheduleDto, AdminAnswer, AdminIntent, AdminUserDeviceLine, AdminUserRow, AdminUserSheet, Client, Refused,
};
use tentacle_gpui_kit::components::{InputEvent, InputState, modal, toast};
use tentacle_gpui_kit::engine::Resource;
use tentacle_gpui_kit::{engine, t};

use crate::sheet;
use extras::Extra;

/// `DESKTOP_WIDTH_RIGHTS`.
const WIDTH: f32 = 500.0;

pub struct UserSheet {
    row: AdminUserRow,
    sheet: Resource<AdminUserSheet>,
    open: HashSet<&'static str>,
    /// Les champs en cours d'écriture (leur réglage se fige).
    pending: HashSet<String>,
    /// Le refus d'une écriture (sa clé `userRights:`), sous les champs en cause.
    refusal: Option<(String, Vec<String>)>,
    /// Les nombres (sessions, essais, débit) : la saisie, écrite par « Enregistrer » ou Entrée.
    numbers: Vec<numbers::NumberDraft>,
    /// Les deux champs d'étiquettes : autorisées, bloquées.
    tag_inputs: [Entity<InputState>; 2],
    /// La plage du programme d'accès en cours de composition.
    schedule: AccessScheduleDto,
    /// Les droits que TENTACLE garde : ceux de la Famille, « Accès à Octave ».
    family: Extra,
    octave: Extra,
    /// Les appareils jumelés montrés (un appareil révoqué en sort aussitôt).
    devices: Option<Vec<AdminUserDeviceLine>>,
}

pub fn open(row: AdminUserRow, window: &mut Window, cx: &mut App) {
    let id = row.user.id.clone();
    let view = cx.new(|cx| {
        let mut tag_input = |field: &'static str| {
            let input = cx.new(|cx| InputState::new(window, cx).placeholder(t!("userRights:parental.tagPlaceholder")));
            cx.subscribe_in(
                &input,
                window,
                move |sheet: &mut UserSheet, _, event: &InputEvent, window, cx| match event {
                    InputEvent::PressEnter { .. } => sheet.add_typed_tag(field, window, cx),
                    InputEvent::Change => cx.notify(),
                    _ => {}
                },
            )
            .detach();
            input
        };
        let tag_inputs = [tag_input("allowedTags"), tag_input("blockedTags")];
        UserSheet {
            devices: row.device_lines.clone(),
            row,
            sheet: Resource::load(
                cx,
                |sheet: &mut UserSheet| &mut sheet.sheet,
                move |client| load(client, id),
            ),
            open: HashSet::new(),
            pending: HashSet::new(),
            refusal: None,
            numbers: numbers::drafts(window, cx),
            tag_inputs,
            schedule: AccessScheduleDto {
                day_of_week: "Everyday".to_owned(),
                start_hour: 8.0,
                end_hour: 21.0,
            },
            family: Extra::Idle,
            octave: Extra::Idle,
        }
    });
    sheet::open_sized(view.into(), WIDTH, cx);
}

async fn load(client: Client, user_id: String) -> Result<AdminUserSheet, Refused> {
    match client.ask(AdminIntent::UserSheet { user_id }).await? {
        AdminAnswer::UserSheet(sheet) => Ok(*sheet),
        _ => Err(Refused::internal()),
    }
}

impl UserSheet {
    fn toggle_group(&mut self, group: &'static str, cx: &mut Context<Self>) {
        if !self.open.remove(group) {
            self.open.insert(group);
        }
        cx.notify();
    }

    fn is_pending(&self, field: &str) -> bool {
        self.pending.contains(field)
    }

    /// Le refus du serveur, en mots, pour ce champ ; `None` sinon.
    fn error_for(&self, field: &str) -> Option<String> {
        self.refusal
            .as_ref()
            .filter(|(_, fields)| fields.iter().any(|name| name == field))
            .map(|(key, _)| t!(&format!("userRights:{key}")))
    }

    /// Écrit UN champ.
    fn write_field(&mut self, field: &str, value: Value, cx: &mut Context<Self>) {
        let mut patch = Map::new();
        patch.insert(field.to_owned(), value);
        self.write(patch, false, cx);
    }

    /// Écrit un correctif ; un champ qui engage (`isAdministrator`, `isDisabled`) demande d'abord
    /// la confirmation que le moteur réclame. L'écran prend l'état RELU ; un refus est dit en mots.
    fn write(&mut self, patch: Map<String, Value>, confirmed: bool, cx: &mut Context<Self>) {
        let fields: Vec<String> = patch.keys().cloned().collect();
        self.pending.extend(fields.iter().cloned());
        if self
            .refusal
            .as_ref()
            .is_some_and(|(_, refused)| refused.iter().any(|field| fields.contains(field)))
        {
            self.refusal = None;
        }
        let intent = AdminIntent::UserRightsWrite {
            user_id: self.row.user.id.clone(),
            patch: patch.clone(),
            confirmed,
        };
        let client = engine::client(cx);
        cx.spawn(async move |sheet, cx| {
            let answer = client.ask(intent).await;
            let _ = sheet.update(cx, |sheet, cx| {
                for field in &fields {
                    sheet.pending.remove(field);
                }
                match answer {
                    Ok(AdminAnswer::UserRightsWrite(write)) => {
                        if let Some(field) = write.confirm.clone() {
                            sheet.confirm(field, patch, cx);
                        }
                        if let Some(refusal) = write.refusal.clone() {
                            toast::failed(cx, t!(&format!("userRights:{}", refusal.key)));
                            sheet.refusal = Some((refusal.key, refusal.fields));
                        }
                        if let Some(view) = write.sheet.clone() {
                            sheet.sheet.set(view);
                            toast::show(cx, t!("userRights:saved"));
                        }
                    }
                    _ => toast::failed(cx, t!("userRights:refusal.unknown")),
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    fn confirm(&mut self, field: String, patch: Map<String, Value>, cx: &mut Context<Self>) {
        let name = self.row.user.name.clone();
        let weak = cx.entity().downgrade();
        modal::open(cx, 400.0, move |_, cx| {
            cx.new(|_| crate::confirm::Confirm {
                title: t!(&format!("userRights:confirm.{field}.title"), name = name.clone()),
                body: t!(&format!("userRights:confirm.{field}.message")),
                confirm: t!(&format!("userRights:confirm.{field}.confirm")),
                on_confirm: Box::new(move |cx: &mut App| {
                    let patch = patch.clone();
                    let _ = weak.update(cx, |sheet, cx| sheet.write(patch, true, cx));
                }),
            })
            .into()
        });
    }
}

impl Render for UserSheet {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // La valeur relue (après écriture, ou changée dans Jellyfin) remplace la saisie d'un nombre ;
        // les droits que Tentacle garde se lisent une fois la politique connue.
        self.sync_numbers(window, cx);
        self.load_extras(cx);
        div()
            .size_full()
            .flex()
            .flex_col()
            .child(self.header(cx))
            .child(
                div()
                    .id("user-sheet-body")
                    .flex_1()
                    .overflow_y_scroll()
                    .px(px(20.0))
                    .py(px(20.0))
                    .flex()
                    .flex_col()
                    .gap(px(24.0))
                    .child(self.activity())
                    .child(self.rights(cx))
                    .child(self.devices_section(cx)),
            )
            .child(self.impersonation(cx))
    }
}
