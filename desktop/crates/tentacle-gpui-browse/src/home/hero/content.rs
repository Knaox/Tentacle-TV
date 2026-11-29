//! Ce que la bannière ÉCRIT sur un titre — `HeroContent`, `HeroEyebrow`, `HeroMetaLine` : le
//! surtitre, le logo (ou le titre écrit), la ligne de faits, le résumé, l'avancement. Les mots et
//! les faits viennent du moteur (`HeroText`).
use gpui::{Div, ObjectFit, SharedString, div, prelude::*, px};
use tentacle_client::HeroSlide;
use tentacle_gpui_kit::cards::markers::ON_MEDIA_PILL;
use tentacle_gpui_kit::images::{ImageBox, Placeholder};
use tentacle_gpui_kit::theme::{self, FONT_DISPLAY, WEIGHT_780, WEIGHT_MEDIUM, WEIGHT_SEMIBOLD};
use tentacle_gpui_kit::{Icon, i18n, icon};

/// La taille du titre écrit : `clamp(2.25rem, 4.6vw, 4.25rem)`.
fn title_size(viewport: f32) -> f32 {
    (viewport * 0.046).clamp(36.0, 68.0)
}

/// Une puce posée sur média (`.chip.chip-on-media`) : 24 de haut, pastille sombre.
fn chip() -> Div {
    div()
        .flex()
        .flex_none()
        .items_center()
        .gap(px(5.0))
        .h(px(24.0))
        .px(px(8.0))
        .rounded(px(6.0))
        .bg(ON_MEDIA_PILL)
        .text_size(px(12.0))
        .line_height(px(12.0))
        .font_weight(WEIGHT_SEMIBOLD)
        .text_color(theme::hex(0xFFFFFF))
}

/// Le point entre deux faits (`h-[3px] w-[3px] bg-on-media-muted`).
fn dot() -> Div {
    let p = theme::palette_of(theme::ThemeMode::Dark);
    div()
        .flex_none()
        .size(px(3.0))
        .rounded(theme::RADIUS_PILL)
        .bg(p.on_media_muted)
}

/// Le surtitre : le libellé du moteur (une clé i18n, ou un texte tel quel).
fn eyebrow(slide: &HeroSlide) -> Div {
    let p = theme::palette_of(theme::ThemeMode::Dark);
    // Une diapositive « Pour vous » : le surtitre CONSTANT « Sélectionné pour vous » (`heroForYou`).
    let label = match (&slide.text.eyebrow.key, &slide.text.eyebrow.text) {
        _ if slide.reco_key.is_some() => i18n::tr("reco:heroForYou"),
        (Some(key), _) => i18n::tr(key),
        (None, Some(text)) => text.clone(),
        _ => String::new(),
    };
    div()
        .mb(px(14.0))
        .text_size(px(12.0))
        .line_height(px(16.0))
        .font_weight(WEIGHT_SEMIBOLD)
        .text_color(p.on_media_primary)
        .child(label.to_uppercase())
}

/// Le logo du titre (`h-32 max-w-[440px] object-contain object-left`), sinon le titre écrit.
fn title(slide: &HeroSlide, viewport: f32) -> Div {
    let p = theme::palette_of(theme::ThemeMode::Dark);
    if slide.logo_url.is_some() {
        return div().mb(px(16.0)).w(px(440.0)).h(px(128.0)).child(
            ImageBox::new(
                SharedString::from(format!("hero-logo-{}", slide.item.id)),
                slide.logo_url.clone(),
            )
            .placeholder(Placeholder::None)
            .object_fit(ObjectFit::Contain)
            .object_left()
            .eager(),
        );
    }
    let size = title_size(viewport);
    // `letter-spacing: -0.03em` (`.titre-banniere`) : GPUI n'a pas d'interlettrage, et sans lui un
    // titre d'une ligne en prenait deux. Le corps est réduit de 4,5 % — la LARGEUR du titre est
    // alors celle de la référence (mesurée : « Mistral Mistral » 458 → 430 points) ; l'interligne
    // reste celui du corps d'origine.
    div()
        .mb(px(16.0))
        .font_family(FONT_DISPLAY)
        .font_weight(WEIGHT_780)
        .text_size(px(size * 0.955))
        .line_height(px(size * 0.98))
        .text_color(p.on_media_primary)
        .line_clamp(2)
        .text_ellipsis()
        .child(slide.text.display_name.clone())
}

/// La ligne de faits : année, classification, note, durée, genres, qualité, langues.
fn meta_line(slide: &HeroSlide) -> Div {
    let p = theme::palette_of(theme::ThemeMode::Dark);
    let text = &slide.text;
    let mut line = div()
        .mb(px(14.0))
        .flex()
        .flex_wrap()
        .items_center()
        .gap_x(px(10.0))
        .gap_y(px(6.0))
        .text_size(px(14.0))
        .line_height(px(20.0))
        .text_color(p.on_media_secondary);
    if let Some(year) = text.year {
        line = line.child(
            div()
                .font_weight(WEIGHT_SEMIBOLD)
                .text_color(p.on_media_primary)
                .child(year.to_string()),
        );
    }
    if let Some(rating) = &text.official_rating {
        line = line.child(chip().child(rating.clone()));
    }
    if let Some(rating) = text.community_rating {
        line = line.child(
            chip()
                .child(icon(Icon::StarFill, px(14.0), p.on_media_primary))
                .child(format!("{rating:.1}")),
        );
    }
    if let Some(runtime) = &text.runtime {
        line = line.child(dot()).child(div().child(runtime.clone()));
    }
    if !text.genres.is_empty() {
        line = line.child(dot()).child(div().child(text.genres.join(" · ")));
    }
    if !text.quality.is_empty() || text.languages.is_some() {
        let chips = text.quality.iter().map(|quality| chip().child(quality.text.clone()));
        let languages = text.languages.as_ref().map(|pill| chip().child(pill.text.clone()));
        line = line.child(
            div()
                .ml(px(4.0))
                .flex()
                .items_center()
                .gap(px(6.0))
                .children(chips)
                .children(languages),
        );
    }
    line
}

/// Le résumé (`line-clamp-5 text-base leading-relaxed`).
fn overview(slide: &HeroSlide) -> Option<Div> {
    let p = theme::palette_of(theme::ThemeMode::Dark);
    let text = slide.item.overview.clone().filter(|text| !text.is_empty())?;
    Some(
        div()
            .mb(px(24.0))
            .text_size(px(16.0))
            .line_height(px(26.0))
            .text_color(p.on_media_secondary)
            .line_clamp(5)
            .text_ellipsis()
            .child(text),
    )
}

/// L'avancement d'un titre entamé : la jauge et son pourcentage.
fn progress(slide: &HeroSlide) -> Option<Div> {
    let p = theme::palette_of(theme::ThemeMode::Dark);
    let percent = slide.text.progress_percent?;
    let ratio = (percent / 100.0).clamp(0.0, 1.0) as f32;
    Some(
        div()
            .mb(px(20.0))
            .max_w(px(448.0))
            .flex()
            .items_center()
            .gap(px(12.0))
            .child(
                div()
                    .flex_1()
                    .h(px(4.0))
                    .rounded(theme::RADIUS_PILL)
                    .overflow_hidden()
                    // `bg-[rgba(255,255,255,0.18)]` : le rail de la jauge, écrit en dur par le web.
                    .bg(theme::hex_alpha(0xFFFFFF, 0.18))
                    .child(
                        div()
                            .h_full()
                            .w(gpui::relative(ratio))
                            .rounded(theme::RADIUS_PILL)
                            .bg(theme::gauge_gradient()),
                    ),
            )
            .child(
                div()
                    .text_size(px(12.0))
                    .line_height(px(16.0))
                    .font_weight(WEIGHT_MEDIUM)
                    .text_color(p.on_media_secondary)
                    .child(format!("{} %", percent.round() as i64)),
            ),
    )
}

/// Le bloc de texte d'une diapositive (`max-w-xl`), au-dessus de ses actions.
pub fn text_block(slide: &HeroSlide, viewport: f32) -> Div {
    div()
        .child(eyebrow(slide))
        .child(title(slide, viewport))
        .child(meta_line(slide))
        .children(overview(slide))
        .children(progress(slide))
}
