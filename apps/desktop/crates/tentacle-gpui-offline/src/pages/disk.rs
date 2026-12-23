//! LE DISQUE EST UN RUBAN : chaque titre gardé y a sa part, à sa taille et dans ses couleurs, un transfert
//! à demi éteint ; ce qui reste est libre. Un clic ouvre la fiche.
//!
//! Les parts entre titres sont vraies. Celle des titres sur le disque, elle, est tenue à deux cinquièmes au
//! moins : quatre gigaoctets sur mille ne se verraient pas. Les chiffres dessous disent la place exacte.
use std::collections::HashMap;

use gpui::{AnyElement, Div, Rgba, SharedString, div, prelude::*, px, relative};
use tentacle_client::{OfflineListEntry, OfflineStatus};
use tentacle_gpui_kit::components::tip;
use tentacle_gpui_kit::ribbon::{Ribbon, RibbonLook, RibbonSource};
use tentacle_gpui_kit::theme::{self, WEIGHT_BOLD};
use tentacle_gpui_kit::{bench, route, t};

use super::row::title_of;
use super::thumb::{Art, art};
use crate::format;

const HEIGHT: f32 = 74.0;
/// Le coin de la bande, et le trait entre deux titres (`border-right` de la maquette).
const CORNER: f32 = 10.0;
const SEAM: f32 = 2.0;
const LEAST_USED: f32 = 0.4;
/// Au-delà, les plus petits titres se fondent en une seule part (le kit garde 160 rubans).
const MOST: usize = 90;

/// La part du ruban que prennent les titres. PUR.
pub fn used_share(used: f64, free: Option<f64>) -> f32 {
    if used <= 0.0 {
        return 0.0;
    }
    let real = free.map_or(1.0, |free| (used / (used + free.max(0.0)).max(1.0)) as f32);
    real.clamp(LEAST_USED, 1.0)
}

/// La taille d'un titre : attendue pendant son transfert, réelle ensuite.
pub fn size_of(entry: &OfflineListEntry) -> i64 {
    entry.file.expected_size.unwrap_or(0).max(entry.file.bytes_done).max(0)
}

fn segment(
    entry: &OfflineListEntry,
    (share, first, seam): (f32, bool, Option<Rgba>),
    remote: &HashMap<String, String>,
    comma: bool,
) -> AnyElement {
    let file = &entry.file;
    let id = SharedString::from(format!("offline.disk.{}", file.id));
    let picture = if entry.index_number.is_some() {
        Art::Still
    } else {
        Art::Poster
    };
    let picture = art(&file.item_id, picture).or_else(|| remote.get(&file.item_id).cloned());
    let target = format!("/media/{}", file.item_id);
    let label = format!(
        "{}, {}",
        title_of(entry, false),
        format::bytes(Some(size_of(entry)), comma)
    );
    div()
        .id(id.clone())
        .relative()
        .children(bench::probe(id))
        .h_full()
        .w(relative(share))
        .flex_none()
        .opacity(if file.status == OfflineStatus::Complete {
            1.0
        } else {
            0.5
        })
        .cursor_pointer()
        .hover(|style| style.opacity(0.8))
        .tooltip(tip(label))
        .overflow_hidden()
        .child(strip(
            Ribbon::new(RibbonSource::new(&file.item_id, picture.as_deref())),
            first,
        ))
        .children(seam.map(|color| div().absolute().top_0().right_0().h_full().w(px(SEAM)).bg(color)))
        .on_click(move |_, _, cx| route::navigate(target.as_str(), cx))
        .into_any_element()
}

/// Le ruban d'une part, bord à bord avec les autres. La première garde les coins de la bande : son ruban
/// arrondi déborde à droite, où sa boîte le coupe droit.
fn strip(ribbon: Ribbon, first: bool) -> Div {
    let strip = div().absolute().inset_0();
    if first {
        strip.right(px(-CORNER)).child(ribbon.look(RibbonLook::Full))
    } else {
        strip.child(ribbon.look(RibbonLook::Spectrum))
    }
}

/// `remote` : l'affiche, chez le serveur, d'un titre dont le disque n'a pas encore l'image.
pub fn ribbon(
    entries: &[OfflineListEntry],
    remote: &HashMap<String, String>,
    (used, free): (Option<i64>, Option<i64>),
    comma: bool,
) -> Div {
    let p = theme::palette();
    // Les plus gros d'abord dans le compte des parts, l'ordre de la page à l'écran.
    let mut sizes: Vec<i64> = entries.iter().map(size_of).collect();
    sizes.sort_unstable_by(|a, b| b.cmp(a));
    let floor = sizes.get(MOST).copied().unwrap_or(-1);
    let shown: Vec<&OfflineListEntry> = entries.iter().filter(|entry| size_of(entry) > floor).collect();
    let total = sizes.iter().map(|size| *size as f64).sum::<f64>();
    let rest = total - shown.iter().map(|entry| size_of(entry) as f64).sum::<f64>();
    let share = |size: f64| (size / total.max(1.0)) as f32;
    let count = shown.len();
    let segments = shown.iter().enumerate().map(|(index, entry)| {
        let last = index + 1 == count && rest <= 0.0;
        let seam = (!last).then_some(p.surface_0);
        segment(entry, (share(size_of(entry) as f64), index == 0, seam), remote, comma)
    });
    let (used_bytes, written) = (used.unwrap_or(0).max(0) as f64, format::bytes(used.or(Some(0)), comma));
    let width = used_share(used_bytes.max(total.min(1.0)), free.map(|free| free as f64));
    div()
        .w_full()
        .child(
            div()
                .relative()
                .children(bench::probe("offline.disk"))
                .w_full()
                .h(px(HEIGHT))
                .rounded(px(CORNER))
                .overflow_hidden()
                .bg(p.fill_subtle)
                .child(
                    div()
                        .h_full()
                        .w(relative(if entries.is_empty() { 0.0 } else { width }))
                        .flex()
                        .children(segments)
                        .when(rest > 0.0, |band| {
                            band.child(div().h_full().w(relative(share(rest))).bg(p.fill_strong))
                        }),
                ),
        )
        .child(
            div()
                .mt(px(10.0))
                .flex()
                .items_baseline()
                .justify_between()
                .gap(px(16.0))
                .text_size(px(15.0))
                .line_height(px(22.5))
                .child(
                    div()
                        .font_weight(WEIGHT_BOLD)
                        .text_color(p.text_primary)
                        .child(t!("mueDetail:usedForTitles", size = written)),
                )
                .children(free.map(|free| {
                    div()
                        .text_color(p.text_tertiary)
                        .child(t!("mueDetail:freeSpace", size = format::bytes(Some(free), comma)))
                })),
        )
}

#[cfg(test)]
mod tests {
    use super::used_share;

    #[test]
    fn the_titles_are_always_seen_and_never_overflow() {
        assert_eq!(used_share(0.0, Some(100.0)), 0.0);
        assert_eq!(used_share(4.0, Some(996.0)), super::LEAST_USED);
        assert_eq!(used_share(60.0, Some(40.0)), 0.6);
        assert_eq!(used_share(5.0, None), 1.0);
    }
}
