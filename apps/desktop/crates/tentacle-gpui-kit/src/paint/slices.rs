//! UN DÉGRADÉ À PLUSIEURS COULEURS. GPUI n'en mêle que deux à la fois : on peint la boîte ENTIÈRE autant
//! de fois qu'il y a de couples, chacune vue par une fente — les coins restent ceux de la boîte.
use gpui::{
    Axis, Bounds, ContentMask, Corners, Pixels, Rgba, Window, linear_color_stop, linear_gradient, point, px, quad,
    transparent_black,
};

/// Peint `stops` (deux au moins, à intervalles égaux) dans `bounds`, le long de `axis`.
pub(crate) fn paint(bounds: Bounds<Pixels>, radius: Pixels, stops: &[Rgba], axis: Axis, window: &mut Window) {
    let radius = radius.min(bounds.size.height / 2.0).min(bounds.size.width / 2.0);
    let slices = stops.len().saturating_sub(1).max(1);
    // Des bords sur des pixels entiers : deux tranches se touchent sans couture.
    let scale = window.scale_factor();
    let across = axis == Axis::Horizontal;
    let (start, length) = if across {
        (bounds.left(), bounds.size.width)
    } else {
        (bounds.top(), bounds.size.height)
    };
    let cut = |i: usize| match i {
        0 => start,
        i if i == slices => start + length,
        i => px((f32::from(start + length * (i as f32 / slices as f32)) * scale).round() / scale),
    };
    // Une seule couche : les tranches ne se recouvrent pas, chacune cherchait pourtant son rang parmi tout ce qui est peint.
    window.paint_layer(bounds, |window| {
        for (i, pair) in stops.windows(2).enumerate() {
            let slice = if across {
                Bounds::from_corners(point(cut(i), bounds.top()), point(cut(i + 1), bounds.bottom()))
            } else {
                Bounds::from_corners(point(bounds.left(), cut(i)), point(bounds.right(), cut(i + 1)))
            };
            let share = |i: usize| i as f32 / slices as f32;
            let fill = linear_gradient(
                if across { 90.0 } else { 180.0 },
                linear_color_stop(pair[0], share(i)),
                linear_color_stop(pair[1], share(i + 1)),
            );
            window.with_content_mask(Some(ContentMask { bounds: slice }), |window| {
                window.paint_quad(quad(
                    bounds,
                    Corners::all(radius),
                    fill,
                    px(0.0),
                    transparent_black(),
                    Default::default(),
                ));
            });
        }
    });
}
