//! « Droits » (`UserRightsPanel`, `RightsGroup`) : la phrase, puis une rubrique repliable par
//! groupe du moteur — titre, état en une ligne (« · » entre ses fragments), chevron —, dépliée sur
//! ses réglages (`bodies.rs`, `parental.rs`) ; ensuite la Famille et la musique, que Tentacle garde.
//! Le contenu d'une rubrique n'est MONTÉ qu'ouverte.
use gpui::{
    Context, Div, FontWeight, InteractiveElement, ParentElement, StatefulInteractiveElement, Styled, div,
    prelude::FluentBuilder, px,
};
use tentacle_client::Client;
use tentacle_gpui_kit::components::{Button, ButtonSize, ButtonVariant};
use tentacle_gpui_kit::engine::{Loadable, Resource};
use tentacle_gpui_kit::{Icon, bench, i18n, icon, t, theme};

use super::UserSheet;
use super::parts::{section, sheet_list};

/// Les rubriques de la politique Jellyfin, dans l'ordre du contrat.
fn group_id(id: &str) -> &'static str {
    match id {
        "account" => "account",
        "libraries" => "libraries",
        "parental" => "parental",
        "playback" => "playback",
        "offline" => "offline",
        _ => "management",
    }
}

impl UserSheet {
    fn reload(&mut self, cx: &mut Context<Self>) {
        let id = self.row.user.id.clone();
        self.sheet = Resource::load(
            cx,
            |sheet: &mut UserSheet| &mut sheet.sheet,
            move |client: Client| super::load(client, id),
        );
        cx.notify();
    }

    /// La lecture a échoué : la phrase, et « Réessayer ».
    fn unreadable(&self, said: String, cx: &mut Context<Self>) -> Div {
        sheet_list()
            .px(px(16.0))
            .py(px(12.0))
            .flex()
            .items_center()
            .gap(px(12.0))
            .child(
                div()
                    .min_w_0()
                    .flex_1()
                    .text_size(px(14.0))
                    .line_height(px(20.0))
                    .text_color(theme::palette().text_secondary)
                    .child(said),
            )
            .child(
                div().flex_none().child(
                    Button::new("user-rights-retry", t!("userRights:retry"))
                        .variant(ButtonVariant::Soft)
                        .size(ButtonSize::Small)
                        .on_click(cx.listener(|sheet, _, _, cx| sheet.reload(cx))),
                ),
            )
    }

    /// `RightsGroup` : le titre et l'état en une ligne, le chevron ; ouverte, son contenu dessous.
    fn group(
        &self,
        id: &'static str,
        first: bool,
        title: String,
        summary: String,
        body: impl FnOnce() -> Div,
        cx: &mut Context<Self>,
    ) -> Div {
        let p = theme::palette();
        let open = self.open.contains(id);
        div()
            .when(!first, |block| block.border_t_1().border_color(p.border_subtle))
            .child(
                div()
                    .id(gpui::ElementId::Name(format!("rights-group-{id}").into()))
                    .min_h(px(56.0))
                    .px(px(16.0))
                    .py(px(12.0))
                    .flex()
                    .items_center()
                    .gap(px(12.0))
                    .cursor_pointer()
                    .hover(|style| style.bg(theme::palette().fill_subtle))
                    .on_click(cx.listener(move |sheet, _, _, cx| sheet.toggle_group(id, cx)))
                    .relative()
                    .children(bench::probe(format!("user.rights.{id}")))
                    .child(
                        div()
                            .min_w_0()
                            .flex_1()
                            .child(
                                div()
                                    .text_size(px(14.0))
                                    .line_height(px(20.0))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(p.text_primary)
                                    .child(title),
                            )
                            .child(
                                div()
                                    .mt(px(2.0))
                                    .text_size(px(12.0))
                                    .line_height(px(16.0))
                                    .text_color(p.text_tertiary)
                                    .line_clamp(2)
                                    .child(summary),
                            ),
                    )
                    .child(icon(
                        if open { Icon::CaretUp } else { Icon::CaretDown },
                        px(16.0),
                        p.text_tertiary,
                    )),
            )
            .when(open, |block| block.child(body()))
    }

    pub(super) fn rights(&self, cx: &mut Context<Self>) -> Div {
        let p = theme::palette();
        let head = section(t!("userRights:sectionTitle"), true).child(
            div()
                .mt(px(-4.0))
                .mb(px(12.0))
                .text_size(px(12.0))
                .line_height(px(19.5))
                .text_color(p.text_tertiary)
                .child(t!("userRights:sectionHint")),
        );
        let view = match self.sheet.state() {
            Loadable::Ready(view) => view.clone(),
            Loadable::Failed(_) => return head.child(self.unreadable(t!("userRights:loadError"), cx)),
            Loadable::Loading => return head.child(sheet_list().h(px(120.0))),
        };
        let Some(rights) = view.rights.clone() else {
            let key = view
                .load_refusal
                .clone()
                .filter(|key| !key.is_empty())
                .unwrap_or_else(|| "loadError".to_owned());
            return head.child(self.unreadable(t!(&format!("userRights:{key}")), cx));
        };
        let mut list = sheet_list();
        for (index, group) in view.groups.iter().enumerate() {
            let id = group_id(group.id);
            let summary = group
                .summary
                .iter()
                .map(|part| {
                    let params: Vec<(&str, String)> = part
                        .values
                        .iter()
                        .map(|(name, value)| (name.as_str(), value.clone()))
                        .collect();
                    i18n::tr_with(&format!("userRights:{}", part.key), &params)
                })
                .collect::<Vec<_>>()
                .join(" · ");
            let open = self.open.contains(id);
            let body = open.then(|| self.group_body(id, &rights, &view, cx));
            list = list.child(self.group(
                id,
                index == 0,
                t!(&format!("userRights:groups.{id}")),
                summary,
                move || body.unwrap_or_else(div),
                cx,
            ));
        }
        // Les droits de la FAMILLE (après « Gestion ») : pas un champ de la politique Jellyfin.
        if view.family_rights {
            let body = self
                .open
                .contains("family")
                .then(|| self.family_body(view.guest_requests_admin, cx));
            list = list.child(self.group(
                "family",
                false,
                t!("familyWeb:accountRights.title"),
                self.family_summary(view.guest_requests_admin),
                move || body.unwrap_or_else(div),
                cx,
            ));
        }
        // La MUSIQUE : « Accès à Octave » et les droits Jellyfin qui la touchent.
        if view.octave_rights {
            let body = self
                .open
                .contains("octave")
                .then(|| self.octave_body(&rights, &view, cx));
            list = list.child(self.group(
                "octave",
                false,
                t!("userRights:octave.title"),
                self.octave_summary(&rights, &view),
                move || body.unwrap_or_else(div),
                cx,
            ));
        }
        head.when(view.options_failed, |head| {
            head.child(
                div()
                    .mb(px(8.0))
                    .text_size(px(12.0))
                    .text_color(p.status_warning_fg)
                    .child(t!("userRights:optionsError")),
            )
        })
        .child(list)
    }
}
