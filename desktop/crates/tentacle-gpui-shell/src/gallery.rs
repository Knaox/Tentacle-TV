//! La GALERIE du kit (`/dev/kit`) : chaque composant commun sur une page, à juger au banc en sombre
//! ET en clair (`{"op":"go","route":"/dev/kit"}`, `{"op":"theme","mode":"light"}`, `shot`). La
//! référence vivante des sessions d'écrans : un composant nouveau du kit y paraît.
use gpui::{Context, Entity, IntoElement, Render, ScrollHandle, SharedString, Window, div, prelude::*, px};
use tentacle_gpui_kit::components::{
    Button, ButtonSize, ButtonVariant, Field, IconButton, InputState, MenuItem, check, dropdown, eyebrow, kbd, menu,
    menu_label, menu_separator, modal, panel, sheet, skeleton, tile, tip, toast,
};
use tentacle_gpui_kit::theme::{self, TextScaleExt};
use tentacle_gpui_kit::{Icon, page, route};

pub struct GalleryPage {
    name: Entity<InputState>,
    secret: Entity<InputState>,
    menu_open: bool,
    /// La valeur du curseur de démonstration (`Range`).
    range: f32,
    controls: Entity<crate::gallery_controls::ControlsSample>,
    scroll: ScrollHandle,
}

impl GalleryPage {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        Self {
            name: cx.new(|cx| InputState::new(window, cx).placeholder("Adresse du serveur")),
            secret: cx.new(|cx| InputState::new(window, cx).masked(true).placeholder("Mot de passe")),
            menu_open: false,
            range: 0.3,
            controls: cx.new(|cx| crate::gallery_controls::ControlsSample::new(window, cx)),
            scroll: page::scroll(cx),
        }
    }
}

fn section(title: &'static str, body: impl IntoElement) -> impl IntoElement {
    div().flex().flex_col().gap(px(12.0)).child(eyebrow(title)).child(body)
}

fn row() -> gpui::Div {
    div().flex().flex_wrap().items_center().gap(px(12.0))
}

/// La feuille d'essai d'une modale.
struct SampleSheet;

impl Render for SampleSheet {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let p = theme::palette();
        div()
            .p(px(24.0))
            .flex()
            .flex_col()
            .gap(px(16.0))
            .child(div().text_scale(theme::HEADING_1).child("Une modale"))
            .child(
                div()
                    .text_color(p.text_secondary)
                    .child("Le voile et Échap la referment ; la feuille monte en entrant."),
            )
            .child(
                row().justify_end().child(
                    Button::new("modal-close", "Fermer")
                        .variant(ButtonVariant::Solid)
                        .on_click(|_, _, cx| modal::close(cx)),
                ),
            )
    }
}

impl Render for GalleryPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = theme::palette();
        let variants = [
            ("Lire", ButtonVariant::Play),
            ("Principal", ButtonVariant::Solid),
            ("Doux", ButtonVariant::Soft),
            ("Sur image", ButtonVariant::OnMedia),
            ("Discret", ButtonVariant::Ghost),
            ("Danger", ButtonVariant::Danger),
            ("Accent", ButtonVariant::Accent),
        ];
        let buttons = row().children(variants.iter().enumerate().map(|(index, (label, variant))| {
            Button::new(("gallery-variant", index), *label)
                .variant(*variant)
                .icon(Icon::PlayFill)
        }));
        let sizes = row()
            .child(
                Button::new("gallery-small", "Petit")
                    .size(ButtonSize::Small)
                    .variant(ButtonVariant::Solid),
            )
            .child(Button::new("gallery-medium", "Moyen").variant(ButtonVariant::Solid))
            .child(
                Button::new("gallery-large", "Grand")
                    .size(ButtonSize::Large)
                    .variant(ButtonVariant::Solid),
            )
            .child(
                Button::new("gallery-disabled", "Désactivé")
                    .variant(ButtonVariant::Solid)
                    .disabled(true),
            )
            .child(IconButton::new("gallery-heart", Icon::Heart).tooltip_text("Ajouter aux favoris"))
            .child(IconButton::new("gallery-heart-on", Icon::HeartFill).on(true))
            .child(kbd(tentacle_gpui_kit::keys::search_shortcut()));
        let fields = row()
            .items_start()
            .child(div().w(px(320.0)).child(Field::new(&self.name).label("Serveur")))
            .child(div().w(px(320.0)).child(Field::new(&self.secret).label("Mot de passe")))
            .child(
                div()
                    .w(px(320.0))
                    .child(Field::new(&self.name).label("Invalide").invalid(true)),
            );
        let list = menu()
            .child(menu_label("Trier par"))
            .child(MenuItem::new("gallery-sort-name", "Titre").checked(true))
            .child(MenuItem::new("gallery-sort-date", "Date d'ajout").checked(false))
            .child(menu_separator())
            .child(MenuItem::new("gallery-info", "Plus d'infos").icon(Icon::Info))
            .child(MenuItem::new("gallery-delete", "Supprimer").danger());
        let trigger = Button::new("gallery-menu", "Ouvrir le menu ancré").on_click(cx.listener(|this, _, _, cx| {
            this.menu_open = !this.menu_open;
            cx.notify();
        }));
        let anchored = dropdown(
            "gallery-dropdown",
            self.menu_open,
            trigger,
            menu()
                .child(MenuItem::new("gallery-anchored-1", "Première"))
                .child(MenuItem::new("gallery-anchored-2", "Seconde")),
            cx.listener(|this, _, _, cx| {
                this.menu_open = false;
                cx.notify();
            }),
        );
        let overlays = row()
            .items_start()
            .child(anchored)
            .child(
                Button::new("gallery-modal", "Ouvrir une modale")
                    .on_click(|_, _, cx| modal::open(cx, 480.0, |_, cx| cx.new(|_| SampleSheet).into())),
            )
            .child(
                Button::new("gallery-toast", "Montrer un avis")
                    .on_click(|_, _, cx| toast::show(cx, "Ajouté à Ma liste")),
            );
        let surfaces = row()
            .items_start()
            .child(list)
            .child(panel().p(px(20.0)).w(px(240.0)).child("Un panneau (.ui-panel)"))
            .child(tile("gallery-tile", false).p(px(16.0)).child("Une tuile"))
            .child(tile("gallery-tile-on", true).p(px(16.0)).child("Tuile choisie"))
            .child(sheet().p(px(20.0)).child("Une feuille (.ui-sheet)"))
            .child(row().child(check(true)).child(check(false)))
            .child(skeleton("gallery-skeleton", px(120.0), px(72.0), theme::RADIUS_LG));
        let palette = row().children(
            [
                ("surface-0", p.surface_0),
                ("surface-1", p.surface_1),
                ("surface-2", p.surface_2),
                ("surface-3", p.surface_3),
                ("surface-4", p.surface_4),
                ("accent", p.accent),
                ("brand", p.brand),
            ]
            .map(|(name, color)| {
                div()
                    .flex()
                    .flex_col()
                    .gap(px(4.0))
                    .child(
                        div()
                            .size(px(56.0))
                            .rounded(theme::RADIUS_MD)
                            .bg(color)
                            .border_1()
                            .border_color(p.border_subtle),
                    )
                    .child(
                        div()
                            .text_size(px(11.0))
                            .text_color(p.text_tertiary)
                            .child(SharedString::from(name)),
                    )
            }),
        );
        let typography = div()
            .flex()
            .flex_col()
            .gap(px(6.0))
            .child(
                div()
                    .text_scale(theme::DISPLAY_2)
                    .child("Bricolage Grotesque — DISPLAY_2"),
            )
            .child(div().text_scale(theme::HEADING_1).child("Titre de section — HEADING_1"))
            .child(
                div()
                    .text_color(p.text_secondary)
                    .child("Figtree, le texte courant : « Là où vous en étiez », Ça, c'est fait ! 0123456789"),
            )
            .child(
                div()
                    .text_size(px(12.0))
                    .text_color(p.text_tertiary)
                    .child("Texte tertiaire, 12 points."),
            );
        div()
            .id("gallery-scroll")
            .size_full()
            .overflow_y_scroll()
            .track_scroll(&self.scroll)
            .child(
                div()
                    .pt(theme::TOPNAV_HEIGHT + px(24.0))
                    .px(theme::ROW_GUTTER_DESKTOP)
                    .pb(px(96.0))
                    .flex()
                    .flex_col()
                    .gap(px(32.0))
                    .child(div().text_scale(theme::DISPLAY_3).child("Le kit"))
                    .child(section(
                        "Boutons — buttons.css",
                        div().flex().flex_col().gap(px(12.0)).child(buttons).child(sizes),
                    ))
                    .child(section("Champs — .field", fields))
                    .child(section(
                        "Curseur — .ctl-range",
                        div().w(px(320.0)).child(
                            tentacle_gpui_kit::components::Range::new("gallery-range", self.range, 0.0..=1.0)
                                .step(0.1)
                                .on_change({
                                    let me = cx.weak_entity();
                                    move |value, _, cx| {
                                        me.update(cx, |page, cx| {
                                            page.range = value;
                                            cx.notify();
                                        })
                                        .ok();
                                    }
                                }),
                        ),
                    ))
                    .child(section("Contrôles — controls.css", self.controls.clone()))
                    .child(section("Menu, modale, avis", overlays))
                    .child(section("Surfaces — overlays.css", surfaces))
                    .child(section("Couleurs", palette))
                    .child(section("Typographie", typography)),
            )
    }
}

pub(crate) fn register(cx: &mut gpui::App) {
    route::register(cx, "/dev/kit", |_, _, window, cx| {
        cx.new(|cx| GalleryPage::new(window, cx)).into()
    });
}

/// L'infobulle d'un bouton d'icône (le kit n'en pose pas d'office).
trait TooltipText {
    fn tooltip_text(self, text: &'static str) -> gpui::Stateful<gpui::Div>;
}

impl TooltipText for IconButton {
    fn tooltip_text(self, text: &'static str) -> gpui::Stateful<gpui::Div> {
        div().id("gallery-tip-host").child(self).tooltip(tip(text))
    }
}
