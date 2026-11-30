//! Les PIÈCES de la feuille (`DownloadDialogParts.tsx`, `ModalHeader.tsx`, `ui/SheetSegments.tsx`,
//! `AutoDeleteSelect.tsx`) : en-tête, tuiles de variante, paliers de l'Allégé, ligne « Supprimer
//! après visionnage » et son menu, refus d'espace, pied — aux règles CSS de la référence.
use gpui::{App, ClickEvent, Context, Div, MouseDownEvent, SharedString, Window, div, prelude::*, px};
use tentacle_client::OfflineTitlePlan;
use tentacle_gpui_kit::components::{MenuItem, dropdown, eyebrow, menu, tile, tip};
use tentacle_gpui_kit::theme;
use tentacle_gpui_kit::{Icon, i18n, icon};

use super::sheet::KeepSheet;

/// `AUTO_DELETE_DELAYS` et leurs libellés (`DELAY_LABEL_KEYS`).
pub(crate) const DELAYS: [(i64, &str); 5] = [
    (0, "downloads:autoDeleteImmediate"),
    (60, "downloads:autoDeleteDelay1h"),
    (360, "downloads:autoDeleteDelay6h"),
    (720, "downloads:autoDeleteDelay12h"),
    (1440, "downloads:autoDeleteDelay24h"),
];

pub(crate) fn delay_label(delay: Option<i64>) -> String {
    let key = delay
        .and_then(|minutes| DELAYS.iter().find(|(value, _)| *value == minutes))
        .map_or("downloads:autoDeleteOff", |(_, key)| key);
    i18n::tr(key)
}

/// Une tuile de variante (`VariantTile`) : `ui-tile`, la retenue au fond d'accent doux.
fn variant_tile(id: &'static str, selected: bool, label: String, description: String) -> gpui::Stateful<Div> {
    let p = theme::palette();
    tile(id, selected)
        .flex()
        .flex_col()
        .flex_1()
        .flex_basis(px(176.0))
        .min_w_0()
        .gap(px(4.0))
        .p(px(14.0))
        .child(
            div()
                .text_size(px(15.0))
                .line_height(px(18.75))
                .font_weight(theme::WEIGHT_SEMIBOLD)
                .text_color(p.text_primary)
                .child(label),
        )
        .child(
            div()
                .text_size(px(13.0))
                .line_height(px(17.875))
                .text_color(p.text_secondary)
                .child(description),
        )
}

/// La qualité : les deux tuiles, puis les paliers de l'Allégé quand il est choisi.
pub fn quality(sheet: &KeepSheet, plan: Option<&OfflineTitlePlan>, cx: &mut Context<KeepSheet>) -> Div {
    let p = theme::palette();
    let light = sheet.choices().light;
    // Sans droit à l'Allégé, sa tuile n'est PAS rendue (ni grisée, ni cadenassée).
    let can_light = plan.is_some_and(|plan| !plan.light_presets.is_empty());
    let mut tiles = div().flex().flex_wrap().items_stretch().gap(px(10.0)).child(
        variant_tile(
            "offline.keep.original",
            !light,
            i18n::tr("downloads:variantOriginal"),
            i18n::tr("downloads:variantOriginalDesc"),
        )
        .on_click(cx.listener(|sheet, _, _, cx| sheet.choose(|choices| choices.light = false, cx))),
    );
    if can_light {
        tiles = tiles.child(
            variant_tile(
                "offline.keep.light",
                light,
                i18n::tr("downloads:variantLight"),
                i18n::tr("downloads:variantLightDesc"),
            )
            .on_click(cx.listener(|sheet, _, _, cx| sheet.choose(|choices| choices.light = true, cx))),
        );
    }
    let segments = (light && can_light).then(|| {
        // `ctl-segmented` : la pilule d'encre (`surface-2`, 3 de marge) ; la retenue sur `surface-4`.
        let chosen = sheet.choices().preset.clone();
        div()
            .flex()
            .self_start()
            .gap(px(2.0))
            .p(px(3.0))
            .rounded(theme::RADIUS_PILL)
            .bg(p.surface_2)
            .children(
                plan.into_iter()
                    .flat_map(|plan| plan.light_presets.clone())
                    .map(|preset| {
                        let selected = chosen.as_deref() == Some(preset.id.as_str());
                        let id = preset.id.clone();
                        div()
                            .id(SharedString::from(format!("offline.keep.preset.{}", preset.id)))
                            .flex()
                            .items_center()
                            .justify_center()
                            .min_h(px(34.0))
                            .px(px(12.0))
                            .rounded(theme::RADIUS_PILL)
                            .text_size(px(13.0))
                            .font_weight(theme::WEIGHT_SEMIBOLD)
                            .cursor_pointer()
                            .map(|segment| {
                                if selected {
                                    segment.bg(p.surface_4).text_color(p.text_primary)
                                } else {
                                    segment
                                        .text_color(p.text_secondary)
                                        .hover(|style| style.bg(p.fill_soft))
                                }
                            })
                            .child(preset.label.clone())
                            .on_click(cx.listener(move |sheet, _, _, cx| {
                                let id = id.clone();
                                sheet.choose(|choices| choices.preset = Some(id), cx)
                            }))
                    }),
            )
    });
    div()
        .flex()
        .flex_col()
        .gap(px(10.0))
        .child(eyebrow(i18n::tr("downloads:presetLabel")))
        .child(tiles)
        .children(segments)
}

/// « Supprimer après visionnage » et son délai (`.field.h-9.w-auto` : un menu à la place du
/// `<select>` natif).
pub fn delete_row(sheet: &KeepSheet, cx: &mut Context<KeepSheet>) -> Div {
    let p = theme::palette();
    let chosen = sheet.choices().delete_after;
    let trigger = div()
        .id("offline.keep.delete")
        .flex()
        .items_center()
        .justify_between()
        .gap(px(8.0))
        // Le `<select>` de la référence : 143,5 de large pour « Désactivée », son chevron au bord.
        .min_w(px(143.5))
        .h(px(36.0))
        .px(px(14.0))
        .rounded(theme::RADIUS_MD)
        .bg(p.fill_subtle)
        .border_1()
        .border_color(p.border_subtle)
        .text_size(px(14.0))
        .text_color(p.text_primary)
        .cursor_pointer()
        // `title` du `<select>` de CEF (`AutoDeleteSelect.tsx`, H-6).
        .tooltip(tip(i18n::tr("downloads:autoDeleteAfterWatch")))
        .child(delay_label(chosen))
        .child(icon(Icon::CaretDownBold, px(12.0), p.text_secondary))
        .on_click(cx.listener(|sheet, _, _, cx| {
            sheet.delete_menu = !sheet.delete_menu;
            cx.notify();
        }));
    let mut list = menu().child(
        MenuItem::new("offline.keep.delete.off", i18n::tr("downloads:autoDeleteOff"))
            .checked(chosen.is_none())
            .on_click(pick(None, cx)),
    );
    for (minutes, key) in DELAYS {
        list = list.child(
            MenuItem::new(
                SharedString::from(format!("offline.keep.delete.{minutes}")),
                i18n::tr(key),
            )
            .checked(chosen == Some(minutes))
            .on_click(pick(Some(minutes), cx)),
        );
    }
    let close = cx.listener(|sheet: &mut KeepSheet, _: &MouseDownEvent, _, cx| {
        sheet.delete_menu = false;
        cx.notify();
    });
    div()
        .flex()
        .flex_wrap()
        .items_center()
        .justify_between()
        .gap(px(12.0))
        .rounded(theme::RADIUS_XL)
        .bg(p.surface_2)
        .py(px(10.0))
        .pl(px(14.0))
        .pr(px(10.0))
        .child(
            div()
                .text_size(px(14.0))
                .line_height(px(20.0))
                .text_color(p.text_secondary)
                .child(i18n::tr("downloads:autoDeleteAfterWatch")),
        )
        .child(dropdown(
            "offline.keep.delete.menu",
            sheet.delete_menu,
            trigger,
            list,
            close,
        ))
}

/// Le choix d'un délai dans le menu : il se referme, le plan se refait.
fn pick(value: Option<i64>, cx: &mut Context<KeepSheet>) -> impl Fn(&ClickEvent, &mut Window, &mut App) + 'static {
    cx.listener(move |sheet: &mut KeepSheet, _: &ClickEvent, _, cx| {
        sheet.delete_menu = false;
        sheet.choose(|choices| choices.delete_after = value, cx);
    })
}
