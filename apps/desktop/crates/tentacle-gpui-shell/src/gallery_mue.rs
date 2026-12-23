//! La GALERIE de la « Mue » (`/dev/mue`) : ce que le socle ajoute — les thèmes, un film à l'écran, les
//! titres (très longs, accentués, japonais, arabes), les rubans, les boutons, puces et étiquettes, la
//! glissière de teinte. À juger en sombre et en clair, à 1440 comme à 960.
use gpui::{Context, IntoElement, Render, ScrollHandle, Window, div, prelude::*, px};
use tentacle_gpui_kit::components::{
    Button, ButtonSize, ButtonVariant, Chip, IconButton, Range, Segmented, Switch, TitleSize, Tone, cap, empty_state,
    panel, tag, title,
};
use tentacle_gpui_kit::ribbon::{Ribbon, RibbonLook, RibbonSource};
use tentacle_gpui_kit::theme::{self, FilmMode, Scope, Skin, choice, live, scoped, themes};
use tentacle_gpui_kit::{Icon, i18n, page, route};

/// Quatre films, tels que `extract` tire leurs couleurs.
const FILMS: [(&str, Skin); 4] = [
    ("Spring", Skin::new(208.0, 0.062, 32.0, 0.165, 0.72)),
    ("Sueurs froides", Skin::new(36.0, 0.075, 45.0, 0.19, 0.74)),
    ("Charge", Skin::new(268.0, 0.078, 196.0, 0.125, 0.84)),
    ("Rashōmon", Skin::new(92.0, 0.055, 96.0, 0.18, 0.87)),
];

const TITLES: [&str; 6] = [
    "Tears of Steel",
    "Dr. Folamour ou : comment j'ai appris à ne plus m'en faire et à aimer la bombe",
    "Élégie d'une île, 2049",
    "Rashōmon · Łódź · Şişli",
    "七人の侍",
    "المومياء",
];

pub struct MuePage {
    hue: f32,
    scroll: ScrollHandle,
}

fn section(name: &'static str, body: impl IntoElement) -> impl IntoElement {
    div().flex().flex_col().gap(px(14.0)).child(cap(name)).child(body)
}

fn row() -> gpui::Div {
    div().flex().flex_wrap().items_center().gap(px(10.0))
}

fn colors() -> gpui::Div {
    let themes = themes::READY.iter().map(|ready| {
        let on = themes::ready_of(live::theme()).is_some_and(|worn| worn.id == ready.id);
        Chip::new(
            format!("mue-theme-{}", ready.id),
            i18n::tr(&format!("mue:theme.{}", ready.id)),
        )
        .on(on)
        .on_click(|_, _, cx| choice::choose(ready.skin, cx))
    });
    let modes = FilmMode::ALL
        .into_iter()
        .fold(Segmented::new("mue-mode"), |modes, mode| {
            modes.option(mode.id(), i18n::tr(&format!("mue:film.{}", mode.id())))
        });
    let films = FILMS.iter().map(|(name, skin)| {
        let on = live::film() == Some(*skin);
        // Chaque carte est le territoire de SON film.
        scoped(Scope::Film(*skin), || {
            let p = theme::palette();
            div()
                .id(*name)
                .w(px(220.0))
                .p(px(16.0))
                .flex()
                .flex_col()
                .gap(px(12.0))
                .rounded(px(18.0))
                .bg(p.surface_1)
                .text_color(p.text_primary)
                .cursor_pointer()
                .when(on, |card| card.border_2().border_color(p.accent))
                .child(title(*name, TitleSize::D3).max_width(px(188.0)))
                .child(div().text_color(p.text_tertiary).child("2019 · 8 min"))
                .child(
                    row()
                        .child(
                            Button::new(format!("mue-play-{name}"), "Lire")
                                .icon(Icon::PlayFill)
                                .variant(ButtonVariant::Play)
                                .size(ButtonSize::Small),
                        )
                        .child(tag("4K", Tone::Key)),
                )
                .on_click(move |_, _, cx| live::set_film((!on).then_some(*skin), cx))
        })
    });
    div()
        .flex()
        .flex_col()
        .gap(px(16.0))
        .child(row().children(themes))
        .child(
            row().child(modes.selected(live::film_mode().id()).on_select(|id, _, cx| {
                if let Some(mode) = FilmMode::from_id(id) {
                    choice::choose_film_mode(mode, cx);
                }
            })),
        )
        .child(row().gap(px(14.0)).children(films))
}

fn titles(room: gpui::Pixels) -> gpui::Div {
    div()
        .flex()
        .flex_col()
        .gap(px(20.0))
        .children(TITLES.map(|text| title(text, TitleSize::D0).max_width(room.min(px(900.0))).lines(2)))
        .child(title("Une page", TitleSize::D1).max_width(room))
        .child(title("Une feuille, un titre de liste", TitleSize::D2).max_width(room))
        .child(title("Là où vous en étiez", TitleSize::D3).max_width(room))
}

fn ribbons() -> gpui::Div {
    // Le banc y met un vrai titre (`bench::ribbon`).
    let source = |name: &str| crate::bench::ribbon::shown().unwrap_or_else(|| RibbonSource::new(name, None));
    div()
        .flex()
        .flex_col()
        .gap(px(18.0))
        .child(Ribbon::new(source("mue-a")).look(RibbonLook::Thin).progress(0.41))
        .child(Ribbon::new(source("mue-b")).progress(0.64))
        .child(Ribbon::new(source("mue-c")).look(RibbonLook::Thick).progress(0.27))
        .child(
            Ribbon::new(source("mue-d"))
                .look(RibbonLook::Full)
                .progress(0.52)
                .chapters(&[0.2, 0.45, 0.7]),
        )
        .child(
            Ribbon::new(source("mue-e"))
                .look(RibbonLook::Player { hovered: false })
                .progress(0.3),
        )
        .child(Ribbon::new(source("mue-f")))
}

fn buttons() -> gpui::Div {
    let sized = |size: ButtonSize, id: &str| {
        row()
            .child(
                Button::new(format!("{id}-k"), "Reprendre")
                    .icon(Icon::PlayFill)
                    .variant(ButtonVariant::Play)
                    .size(size),
            )
            .child(Button::new(format!("{id}-s"), "Voir la fiche").size(size))
            .child(
                Button::new(format!("{id}-m"), "Sur image")
                    .variant(ButtonVariant::OnMedia)
                    .size(size),
            )
            .child(
                Button::new(format!("{id}-g"), "Quitter")
                    .variant(ButtonVariant::Ghost)
                    .size(size),
            )
            .child(
                IconButton::new(format!("{id}-r"), Icon::Heart)
                    .variant(ButtonVariant::Soft)
                    .size(size),
            )
            .child(
                IconButton::new(format!("{id}-o"), Icon::HeartFill)
                    .variant(ButtonVariant::Soft)
                    .on(true)
                    .size(size),
            )
    };
    let video = scoped(Scope::Video, || {
        row()
            .p(px(16.0))
            .rounded(px(18.0))
            .bg(theme::palette().surface_1)
            .child(
                Button::new("mue-white", "Lire")
                    .icon(Icon::PlayFill)
                    .variant(ButtonVariant::White),
            )
            .child(IconButton::new("mue-grey", Icon::BookmarkSimple).variant(ButtonVariant::Grey))
            .child(Button::new("mue-grey-label", "Sur vidéo").variant(ButtonVariant::Grey))
    });
    div()
        .flex()
        .flex_col()
        .gap(px(14.0))
        .child(sized(ButtonSize::Large, "mue-l"))
        .child(sized(ButtonSize::Medium, "mue-m"))
        .child(sized(ButtonSize::Small, "mue-s"))
        .child(
            row()
                .child(
                    Button::new("mue-off", "Désactivé")
                        .variant(ButtonVariant::Play)
                        .disabled(true),
                )
                .child(Button::new("mue-danger", "Supprimer").variant(ButtonVariant::Danger))
                .child(Button::new("mue-accent", "Accent").variant(ButtonVariant::Accent)),
        )
        .child(video)
}

impl MuePage {
    fn small_things(&self, cx: &mut Context<Self>) -> gpui::Div {
        let me = cx.weak_entity();
        div()
            .flex()
            .flex_col()
            .gap(px(16.0))
            .child(
                row()
                    .child(Chip::new("mue-chip-a", "Couleur").icon(Icon::PaletteFill).on(true))
                    .child(Chip::new("mue-chip-b", "Ajout récent"))
                    .child(Chip::new("mue-chip-c", "Genre").count(3).opens())
                    .child(Chip::new("mue-chip-d", "Éteinte").disabled(true)),
            )
            .child(
                row()
                    .child(tag("4K", Tone::Neutral))
                    .child(tag("Nouveau", Tone::Key))
                    .child(tag("En ligne", Tone::Success))
                    .child(tag("À vérifier", Tone::Warning))
                    .child(tag("Refusé", Tone::Danger))
                    .child(tag("Bon à savoir", Tone::Info)),
            )
            .child(
                row()
                    .child(Switch::new("mue-on", true))
                    .child(Switch::new("mue-off-switch", false))
                    .child(Switch::new("mue-disabled", true).disabled(true)),
            )
            .child(
                div().w(px(320.0)).child(
                    Range::new("mue-hue", self.hue, 0.0..=359.0)
                        .step(1.0)
                        .hues()
                        .on_change(move |value, _, cx| {
                            me.update(cx, |page, cx| {
                                page.hue = value;
                                cx.notify();
                            })
                            .ok();
                            let worn = live::theme();
                            choice::preview(Skin { hue: value, ..worn }, cx);
                        })
                        .on_commit(|_, _, cx| choice::choose(live::theme(), cx)),
                ),
            )
            .child(panel().h(px(220.0)).child(empty_state(
                "Rien à regarder ici",
                "Ce que vous ajoutez à votre liste paraît sur cette page.",
            )))
    }
}

impl Render for MuePage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let room = page::width(window) - theme::ROW_GUTTER_DESKTOP * 2.0;
        div()
            .id("mue-scroll")
            .size_full()
            .overflow_y_scroll()
            .track_scroll(&self.scroll)
            .child(
                div()
                    .pt(theme::TOPNAV_HEIGHT + px(24.0))
                    .px(theme::ROW_GUTTER_DESKTOP)
                    .pb(px(110.0))
                    .flex()
                    .flex_col()
                    .gap(px(40.0))
                    .child(section("Les thèmes, un film à l'écran", colors()))
                    .child(section("Les boutons", buttons()))
                    .child(section(
                        "Puces, étiquettes, interrupteurs, teinte, état vide",
                        self.small_things(cx),
                    ))
                    .child(section("Les rubans", ribbons()))
                    .child(section("Les titres", titles(room))),
            )
    }
}

pub(crate) fn register(cx: &mut gpui::App) {
    route::register(cx, "/dev/mue", |_, _, _, cx| {
        cx.new(|cx| MuePage {
            hue: live::theme().hue,
            scroll: page::scroll(cx),
        })
        .into()
    });
}
