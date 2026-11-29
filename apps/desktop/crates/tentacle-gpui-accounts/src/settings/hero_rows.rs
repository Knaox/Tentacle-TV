//! Accueil et découverte › « Bandeau principal » (`HeroSourcePicker.tsx`) : la source du grand
//! carrousel, dite par ce qu'elle MONTRE — une tuile par source (signe, nom, phrase), la retenue au
//! lavis d'accent. Les deux sources « Pour vous » par genre seulement face à un serveur qui les sert
//! (`heroModesOffered` : la fonction `library.heroRecoKinds`), la valeur en vigueur toujours
//! lisible. Réglage du COMPTE, document `home-layout` (`heroMode`), en « lire avant d'écrire ».
use gpui::{AnyElement, Context, IntoElement, ParentElement, Styled, div, px};
use serde_json::Value;
use tentacle_client::{
    Client, HomeLayout, HomeLayoutInput, LibraryAnswer, LibraryIntent, RemoteHomeAnswer, RemoteHomeIntent,
};
use tentacle_gpui_kit::engine::Refused;
use tentacle_gpui_kit::{Icon, engine, session, t, theme};

use super::controls::{ChoiceTile, choice_tiles};
use super::page::SettingsPage;

/// `HERO_MODES`, dans l'ordre affiché, avec leur signe (`ICONS`) et leurs mots (`HERO_MODE_COPY`).
const MODES: [(&str, Icon, &str); 6] = [
    ("resume", Icon::Play, "heroResume"),
    ("random", Icon::Shuffle, "heroRandom"),
    ("reco", Icon::Sparkle, "heroReco"),
    ("recoMovies", Icon::FilmSlate, "heroRecoMovies"),
    ("recoSeries", Icon::Television, "heroRecoSeries"),
    ("fixed", Icon::BookmarkSimple, "heroFixed"),
];

/// Un réglage d'« Accueil et découverte » vient d'être ÉCRIT (D-40, D-41) : l'accueil et « Pour
/// vous » se redemandent à leur prochaine ouverture au lieu de remontrer leur page en cache (30 s
/// de fraîcheur) — le réglage se voit tout de suite, comme l'invalidation des requêtes du web.
pub(super) fn home_changed(cx: &mut gpui::App) {
    engine::invalidate(cx, &engine::QueryKey::new("home.page", &()));
    engine::invalidate(cx, &engine::QueryKey::new("home.rows", &()));
    engine::invalidate(cx, &engine::QueryKey::new("reco.page", &()));
}

fn reco_kinds_served(cx: &gpui::App) -> bool {
    session::features(cx).is_some_and(|view| {
        view.features
            .iter()
            .any(|feature| feature.key == "library.heroRecoKinds" && feature.available)
    })
}

impl SettingsPage {
    /// Les tuiles de la source ; `None` tant que la mise en page n'est pas lue.
    pub(super) fn hero_source(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let layout = self.docs.layout.get()?;
        let current = layout["heroMode"].as_str().unwrap_or("resume").to_owned();
        let kinds = reco_kinds_served(cx);
        let tiles = MODES
            .iter()
            .filter(|(mode, _, _)| kinds || !mode.starts_with("reco") || *mode == "reco" || *mode == current)
            .map(|(mode, glyph, words)| ChoiceTile {
                id: mode,
                label: t!(&format!("homeSettings:{words}")).into(),
                hint: Some(t!(&format!("homeSettings:{words}Hint")).into()),
                icon: Some(*glyph),
                preview: None,
            })
            .collect();
        let page = cx.entity().downgrade();
        let reco = matches!(current.as_str(), "reco" | "recoMovies" | "recoSeries");
        let p = theme::palette();
        Some(
            div()
                .flex()
                .flex_col()
                .gap(px(12.0))
                .child(choice_tiles("heroSource", &current, tiles, move |mode| {
                    let page = page.clone();
                    Box::new(move |_, _, cx| {
                        page.update(cx, |page, cx| page.write_layout("heroMode", Value::from(mode), cx))
                            .ok();
                    })
                }))
                .children(reco.then(|| {
                    div()
                        .text_size(px(13.0))
                        .text_color(p.text_tertiary)
                        .child(t!("homeSettings:heroFallbackNote"))
                }))
                .into_any_element(),
        )
    }

    /// Pose `key` tout de suite, puis l'écrit au compte ; la réponse du moteur fait foi. La mise en
    /// page se RELIT juste avant d'écrire (les rangées réglées entre-temps ne sont jamais écrasées)
    /// et s'écrit entière, comme le serveur l'attend (`PUT /home-layout` remplace la mise en page ;
    /// le document lu, lui, est enveloppé dans `{ stored, layout, catalog }` — l'écrire tel quel
    /// était refusé : D-40).
    pub(super) fn write_layout(&mut self, key: &'static str, value: Value, cx: &mut Context<Self>) {
        let mut layout = self.docs.layout.get().cloned().unwrap_or(Value::Null);
        if !layout.is_object() {
            layout = Value::Object(Default::default());
        }
        layout[key] = value.clone();
        self.docs.layout.set(layout);
        cx.notify();
        let client = engine::client(cx);
        cx.spawn(async move |page, cx| {
            let saved = save_layout_key(client.clone(), key, value).await;
            let kept = read_layout(client).await.ok();
            let _ = page.update(cx, |page, cx| {
                if let Some(kept) = kept.filter(|_| saved.is_ok()).filter(Value::is_object) {
                    page.docs.layout.set(kept);
                } else if let Ok(kept) = saved {
                    page.docs.layout.set(kept);
                }
                home_changed(cx);
                cx.notify();
            });
        })
        .detach();
    }
}

async fn ask_home(client: &Client, intent: RemoteHomeIntent) -> Result<RemoteHomeAnswer, Refused> {
    match client.ask(LibraryIntent::RemoteHome(intent)).await? {
        LibraryAnswer::RemoteHome(answer) => Ok(answer),
        _ => Err(Refused::internal()),
    }
}

async fn layout_of(client: &Client) -> Result<HomeLayout, Refused> {
    match ask_home(client, RemoteHomeIntent::HomeLayout {}).await? {
        RemoteHomeAnswer::HomeLayout(view) => Ok(view.layout),
        _ => Err(Refused::internal()),
    }
}

/// La mise en page du compte (`heroMode`, `cardDensity`, `rows`…), telle que le moteur la lit —
/// défauts compris quand le compte n'a encore rien choisi.
pub async fn read_layout(client: Client) -> Result<Value, Refused> {
    serde_json::to_value(layout_of(&client).await?).map_err(|_| Refused::internal())
}

/// Relit la mise en page, y pose `key`, l'écrit ENTIÈRE ; rend ce qui a été écrit.
async fn save_layout_key(client: Client, key: &str, value: Value) -> Result<Value, Refused> {
    let current = layout_of(&client).await?;
    let mut input = HomeLayoutInput {
        hero_mode: current.hero_mode,
        hero_fixed_item_id: current.hero_fixed_item_id,
        rows: current.rows,
        card_density: current.card_density,
    };
    match (key, value.as_str()) {
        ("heroMode", Some(mode)) => input.hero_mode = mode.to_owned(),
        ("cardDensity", Some(density)) => input.card_density = density.to_owned(),
        ("heroFixedItemId", text) => input.hero_fixed_item_id = text.map(str::to_owned),
        _ => return Err(Refused::internal()),
    }
    match ask_home(&client, RemoteHomeIntent::HomeLayoutSave { layout: input.clone() }).await? {
        RemoteHomeAnswer::HomeLayoutSave(true) => serde_json::to_value(&input).map_err(|_| Refused::internal()),
        _ => Err(Refused::internal()),
    }
}
