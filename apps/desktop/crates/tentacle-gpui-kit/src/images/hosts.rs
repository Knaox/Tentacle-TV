//! Les images d'un HÔTE de page : lesquelles chargent encore à l'écran, à qui vont les demandes d'un rendu, ce qui
//! part avec une page quittée.
use gpui::App;

use super::{ImagesGlobal, pipeline};

/// Images en service qui chargent encore.
pub fn loading_in_service(cx: &App) -> usize {
    cx.global::<ImagesGlobal>().pipeline.read(cx).loading_in_service()
}

/// Les images À L'ÉCRAN de la page de cet hôte qui chargent encore (la transition de page n'attend
/// que celles-là — jamais celles de la page quittée, ni celles chargées à l'approche).
pub fn loading_on_screen(owner: u64, cx: &App) -> usize {
    cx.global::<ImagesGlobal>().pipeline.read(cx).loading_on_screen(owner)
}

/// Une image à l'écran de cet hôte reste à DEMANDER (sa boîte vient seulement de se mesurer).
pub fn about_to_ask(owner: u64, cx: &App) -> bool {
    cx.global::<ImagesGlobal>().pipeline.read(cx).about_to_ask(owner)
}

/// Mène à leur terme les fondus en cours (page révélée par la transition).
pub fn settle_fades(cx: &mut App) {
    let pipeline = pipeline(cx);
    pipeline.update(cx, |pipeline, _| pipeline.settle_fades());
}

/// Un hôte de page commence son rendu : les images demandées ensuite sont
/// les siennes (`shell::PageHost`).
pub fn enter_owner(owner: u64, cx: &mut App) {
    let pipeline = pipeline(cx);
    pipeline.update(cx, |pipeline, _| pipeline.enter_owner(owner));
}

/// On quitte la page de cet hôte (elle est encore à l'écran, le temps que la suivante arrive).
pub fn step_back(owner: u64, cx: &mut App) {
    let pipeline = pipeline(cx);
    pipeline.update(cx, |pipeline, _| pipeline.step_back(owner));
}

/// L'hôte d'une page quittée est parti : ses images ne servent plus.
pub fn forget_owner(owner: u64, cx: &mut App) {
    let pipeline = pipeline(cx);
    pipeline.update(cx, |pipeline, _| pipeline.forget_owner(owner));
}

/// Un CALQUE d'images à lui (la barre du haut, vue en cache, I-6) : à poser en PREMIER enfant de sa
/// racine, avec `enter_owner(owner)` au début de son rendu — ses images restent en service tant que
/// son DERNIER rendu les a demandées, comme celles d'une page en cache.
pub fn claim(owner: u64) -> impl gpui::IntoElement {
    use gpui::Styled as _;
    gpui::canvas(move |_, _, cx| enter_owner(owner, cx), |_, _, _, _| {})
        .absolute()
        .size_0()
}

/// À poser APRÈS un calque (page, barre) : les demandes des calques suivants ne lui sont plus comptées
/// (I-6 : la photo de la barre était comptée à la page, et rendue par son éviction).
pub fn release() -> impl gpui::IntoElement {
    use gpui::Styled as _;
    gpui::canvas(
        |_, _, cx| {
            let pipeline = pipeline(cx);
            pipeline.update(cx, |pipeline, _| pipeline.set_owner(0));
        },
        |_, _, _, _| {},
    )
    .absolute()
    .size_0()
}
