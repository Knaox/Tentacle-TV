//! La porte de l'apparence (`appearance.*`). Un écran demande ses couleurs EN UNE FOIS ; pendant un geste il
//! passe de l'une à l'autre sans rien redemander.
use std::rc::Rc;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::choice::{Choice, FILM_KEY, SKIN_KEY, key};
use super::colors::{Schemes, hue_track};
use super::handheld::Handheld;
use super::look::{FilmMode, Place};
use super::picture::{SIDE, film_of, memory, reduce};
use super::skin::Skin;
use super::themes;
use super::views::*;
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::session::rapid::codes::base64url_decode;

/// Le plus grand côté d'une image reçue par la porte : au-delà, l'app aurait dû la réduire.
const MAX_SIDE: usize = 256;
/// Les images d'un passage d'un habit à l'autre.
const STEPS: std::ops::RangeInclusive<usize> = 2..=12;

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "camelCase")]
#[ts(export)]
pub enum AppearanceIntent {
    /// Les couleurs de plusieurs lieux (la page, la barre, chaque film qu'on va glisser), en une fois.
    Looks { asks: Vec<AppearanceLookAsk> },
    /// Le chemin d'un habit à l'autre par les TEINTES, en `steps` images (2 à 12), bouts compris.
    Passage {
        from: Box<AppearanceLookAsk>,
        to: Box<AppearanceLookAsk>,
        steps: usize,
    },
    /// Les thèmes prêts, leurs couleurs et les bornes des curseurs.
    Themes,
    /// Un thème à soi, ramené dans ses bornes : son code, et le thème prêt qu'il est peut-être.
    Theme { skin: Skin },
    /// Un code reçu ; `null` : refusé, et rien ne change.
    ReadCode { text: String },
    /// Ce que ce profil a choisi.
    Choice,
    /// Garde pour ce profil ce qui est donné ; le reste ne bouge pas.
    #[serde(rename_all = "camelCase")]
    Choose {
        #[serde(default)]
        #[ts(optional)]
        theme: Option<Skin>,
        #[serde(default)]
        #[ts(optional)]
        film_mode: Option<FilmMode>,
    },
    /// Ce qu'on sait déjà de ces images.
    Pictures { urls: Vec<String> },
    /// Les pixels d'une image, réduits par l'app : ses couleurs, tirées et retenues. `pixels` : RGBA droits,
    /// `width` × `height` (64 × 64 de préférence, 256 au plus), en base64 ; vide : elle ne s'est pas lue.
    Learn {
        url: String,
        pixels: String,
        width: usize,
        height: usize,
    },
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", content = "data", rename_all = "camelCase")]
#[ts(export)]
pub enum AppearanceAnswer {
    Looks(Vec<AppearanceLook>),
    Passage(Vec<Schemes>),
    Themes(Box<AppearanceThemes>),
    Theme(AppearanceTheme),
    ReadCode(Option<AppearanceTheme>),
    Choice(AppearanceChoice),
    Choose(AppearanceChoice),
    Pictures(Vec<AppearancePicture>),
    Learn(AppearancePicture),
}

/// Le choix du profil en cours, relu une fois par profil.
#[derive(Default)]
struct Worn(Option<(Rc<str>, Choice)>);

async fn choice(context: &CoreContext) -> Choice {
    let Some(user) = context.session.user_id() else {
        return Choice::default();
    };
    if let Some(choice) = context.read_state(|worn: &Worn| {
        (worn.0.as_ref())
            .filter(|(owner, _)| **owner == *user)
            .map(|(_, choice)| *choice)
    }) {
        return choice;
    }
    let store = &context.services.store;
    let (skin, film) = (
        store.get(&key(SKIN_KEY, &user)).await,
        store.get(&key(FILM_KEY, &user)).await,
    );
    let readable = skin.is_ok() && film.is_ok();
    let choice = Choice::read(skin.ok().flatten().as_deref(), film.ok().flatten().as_deref());
    // Un stockage qui n'a pas répondu n'a rien dit : on le relira.
    if readable {
        context.with_state(|worn: &mut Worn| worn.0 = Some((user.as_str().into(), choice)));
    }
    choice
}

async fn choose(context: &CoreContext, theme: Option<Skin>, film_mode: Option<FilmMode>) -> Result<Choice, Refusal> {
    let user = context.session.user_id().ok_or(Refusal("no_session"))?;
    let mut next = choice(context).await;
    let store = &context.services.store;
    let failed = |error: crate::host::HostError| Refusal(error.code());
    if let Some(skin) = theme {
        let code = themes::code(skin);
        store.set(&key(SKIN_KEY, &user), &code).await.map_err(failed)?;
        next.theme = themes::parse(&code).unwrap_or(next.theme);
    }
    if let Some(mode) = film_mode {
        store.set(&key(FILM_KEY, &user), mode.id()).await.map_err(failed)?;
        next.film_mode = mode;
    }
    context.with_state(|worn: &mut Worn| worn.0 = Some((user.as_str().into(), next)));
    Ok(next)
}

fn theme_view(skin: Skin) -> AppearanceTheme {
    let skin = skin.clamped();
    AppearanceTheme {
        skin,
        code: themes::code(skin),
        ready: themes::ready_of(skin).map(|ready| ready.id),
    }
}

fn choice_view(choice: Choice) -> AppearanceChoice {
    AppearanceChoice {
        theme: theme_view(choice.theme),
        film_mode: choice.film_mode,
    }
}

/// L'habit demandé, la peau du film qui l'habille, et les images encore à lire.
fn look_of(context: &CoreContext, ask: &AppearanceLookAsk, choice: Choice) -> (Handheld, Option<Skin>, Vec<String>) {
    let theme = ask.theme.map_or(choice.theme, Skin::clamped);
    let mode = ask.film_mode.unwrap_or(choice.film_mode);
    let (film, wants) = match ask.film {
        Some(skin) => (Some(skin.clamped()), Vec::new()),
        None => {
            let urls = ask.pictures.as_deref().unwrap_or_default();
            let seen: Vec<_> = (memory::known(context, urls).iter())
                .map(|picture| picture.seen)
                .collect();
            let (film, wants) = film_of(&seen);
            (film, wants.into_iter().map(|rank| urls[rank].clone()).collect())
        }
    };
    (
        Handheld::of(ask.place.unwrap_or_default(), theme, film, mode),
        film,
        wants,
    )
}

fn schemes_of(place: Place, look: &Handheld) -> Schemes {
    if place == Place::Video {
        Schemes::always_dark(look)
    } else {
        Schemes::of(look)
    }
}

/// Des pixels reçus de l'app : RGBA droits, en base64 (les deux alphabets) ; vides : l'image ne s'est pas lue.
pub fn pixels_of(pixels: &str, width: usize, height: usize) -> Result<Vec<[u8; 4]>, Refusal> {
    if pixels.is_empty() {
        return Ok(Vec::new());
    }
    if !(1..=MAX_SIDE).contains(&width) || !(1..=MAX_SIDE).contains(&height) {
        return Err(Refusal("picture_size"));
    }
    let plain: String = (pixels.trim_end_matches('=').chars())
        .map(|sign| match sign {
            '+' => '-',
            '/' => '_',
            other => other,
        })
        .collect();
    let bytes = base64url_decode(&plain).ok_or(Refusal("picture_unreadable"))?;
    if bytes.len() != width * height * 4 {
        return Err(Refusal("picture_size"));
    }
    Ok(bytes.as_chunks::<4>().0.to_vec())
}

/// Les mêmes, à la taille où une image se lit.
fn sample(pixels: &str, width: usize, height: usize) -> Result<Vec<[u8; 4]>, Refusal> {
    let pixels = pixels_of(pixels, width, height)?;
    Ok(if pixels.is_empty() || (width, height) == (SIDE, SIDE) {
        pixels
    } else {
        reduce(&pixels, width, height, |pixel| pixel)
    })
}

fn picture_view(url: String, picture: memory::Picture) -> AppearancePicture {
    use super::picture::Seen;
    AppearancePicture {
        url,
        wanted: picture.seen == Seen::Unread,
        skin: match picture.seen {
            Seen::Skin(skin) => Some(skin),
            _ => None,
        },
        tone: picture.tone.map(Into::into),
    }
}

fn all_themes() -> AppearanceThemes {
    let (min_key_light, max_key_light) = Skin::KEY_LIGHT;
    AppearanceThemes {
        ready: (themes::READY.iter())
            .map(|ready| AppearanceReadyTheme {
                theme: theme_view(ready.skin),
                schemes: Schemes::of(&Handheld::of(Place::Own, ready.skin, None, FilmMode::default())),
            })
            .collect(),
        max_chroma: Skin::MAX_CHROMA,
        max_key_chroma: Skin::MAX_KEY_CHROMA,
        min_key_light,
        max_key_light,
        key_wakes_under: Skin::KEY_WAKES_UNDER,
        key_awake: Skin::KEY_AWAKE,
        hue_track: hue_track(),
    }
}

pub async fn handle(context: &CoreContext, intent: AppearanceIntent) -> Result<AppearanceAnswer, Refusal> {
    use AppearanceAnswer as A;
    use AppearanceIntent as I;
    Ok(match intent {
        I::Looks { asks } => {
            let choice = choice(context).await;
            let looks = asks.iter().map(|ask| {
                let (look, film, wants) = look_of(context, ask, choice);
                AppearanceLook {
                    film,
                    wants,
                    schemes: schemes_of(ask.place.unwrap_or_default(), &look),
                }
            });
            A::Looks(looks.collect())
        }
        I::Passage { from, to, steps } => {
            let choice = choice(context).await;
            let steps = steps.clamp(*STEPS.start(), *STEPS.end());
            let [(start, ..), (end, ..)] = [&from, &to].map(|ask| look_of(context, ask, choice));
            let place = to.place.filter(|_| from.place == to.place).unwrap_or_default();
            A::Passage(
                (0..steps)
                    .map(|i| schemes_of(place, &start.mix(end, i as f32 / (steps - 1) as f32)))
                    .collect(),
            )
        }
        I::Themes => A::Themes(Box::new(all_themes())),
        I::Theme { skin } => A::Theme(theme_view(skin)),
        I::ReadCode { text } => A::ReadCode(themes::parse(&text).map(theme_view)),
        I::Choice => A::Choice(choice_view(choice(context).await)),
        I::Choose { theme, film_mode } => A::Choose(choice_view(choose(context, theme, film_mode).await?)),
        I::Pictures { urls } => {
            let found = memory::known(context, &urls);
            A::Pictures(
                urls.into_iter()
                    .zip(found)
                    .map(|(url, one)| picture_view(url, one))
                    .collect(),
            )
        }
        I::Learn {
            url,
            pixels,
            width,
            height,
        } => {
            let picture = memory::learn(context, &url, &sample(&pixels, width, height)?);
            A::Learn(picture_view(url, picture))
        }
    })
}
