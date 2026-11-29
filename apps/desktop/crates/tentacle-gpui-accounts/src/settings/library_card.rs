//! La carte d'une bibliothèque (`LibraryPrefCard.tsx`) : `rounded-tile bg-surface-2 px-4 py-3`, le
//! nom (14 / 600), les pastilles de ce qui est choisi, « Modifier » / « Annuler » ; ouverte, un filet
//! puis trois colonnes de champs, et « Enregistrer » (avec « Réinitialiser » si un choix existe).
use gpui::{Context, ParentElement, SharedString, Styled, div, px};
use tentacle_gpui_kit::components::ButtonVariant;
use tentacle_gpui_kit::{t, theme};

use super::library_tracks::{LibraryTracks, language_name, mode_name, small};

fn chip(text: String, accent: bool) -> gpui::Div {
    let p = theme::palette();
    div()
        .h(px(24.0))
        .px(px(10.0))
        .flex()
        .items_center()
        .rounded(theme::RADIUS_PILL)
        .text_size(px(12.0))
        .font_weight(theme::WEIGHT_MEDIUM)
        .bg(if accent { p.accent_soft } else { p.fill_soft })
        .text_color(if accent { p.accent } else { p.text_secondary })
        .child(text)
}

pub fn card(view: &LibraryTracks, id: &str, name: &str, cx: &mut Context<LibraryTracks>) -> gpui::Div {
    let p = theme::palette();
    let pref = view.pref_of(id);
    let draft = view.draft_for(id);
    let mut chips = Vec::new();
    if let Some(pref) = &pref {
        if let Some(audio) = &pref.audio_lang {
            chips.push(chip(
                format!("{} : {}", t!("preferences:audio"), language_name(audio)),
                true,
            ));
        }
        if let Some(subtitle) = &pref.subtitle_lang {
            chips.push(chip(
                format!("ST : {} ({})", language_name(subtitle), mode_name(&pref.subtitle_mode)),
                false,
            ));
        }
    }
    let library = id.to_owned();
    let toggle = small(
        SharedString::from(format!("tracks-edit-{id}")),
        if draft.is_some() {
            t!("common:cancel")
        } else {
            t!("common:edit")
        },
        ButtonVariant::Soft,
    )
    .on_click(cx.listener(move |view, _, _, cx| view.toggle(&library, cx)));
    let head = div()
        .flex()
        .flex_wrap()
        .items_center()
        .justify_between()
        .gap_x(px(16.0))
        .gap_y(px(8.0))
        .child(
            div()
                .text_size(px(14.0))
                .font_weight(theme::WEIGHT_SEMIBOLD)
                .text_color(p.text_primary)
                .child(name.to_owned()),
        )
        .child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap(px(8.0))
                .children(chips)
                .child(toggle),
        );
    let editor = draft.map(|draft| {
        let [audio, subtitle, mode] = view.fields(&draft, cx);
        let library = id.to_owned();
        let actions = div()
            .mt(px(16.0))
            .flex()
            .justify_end()
            .gap(px(8.0))
            .children(pref.is_some().then(|| {
                small(
                    SharedString::from(format!("tracks-reset-{id}")),
                    t!("preferences:reset"),
                    ButtonVariant::Ghost,
                )
                .on_click(cx.listener(move |view, _, _, cx| view.reset(library.clone(), cx)))
            }))
            .child(
                small(
                    SharedString::from(format!("tracks-save-{id}")),
                    t!("common:save"),
                    ButtonVariant::Solid,
                )
                .on_click(cx.listener(|view, _, _, cx| view.save(cx))),
            );
        div()
            .mt(px(12.0))
            .pt(px(16.0))
            .border_t_1()
            .border_color(p.border_subtle)
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap(px(16.0))
                    .child(audio)
                    .child(subtitle)
                    .child(mode),
            )
            .child(actions)
    });
    div()
        .rounded(theme::RADIUS_XL)
        .bg(p.surface_2)
        .px(px(16.0))
        .py(px(12.0))
        .child(head)
        .children(editor)
}
