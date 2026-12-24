//! Admin › Métadonnées (`AdminMetadata.tsx`) : la clé TMDB (`TmdbKeyCard`), le pays des
//! plateformes (`RegionCard`), les bandes-annonces (`TrailersCard`, serveur `trailers.catalog`).
//! Tout passe par le moteur (`admin.metadataPage`, `admin.metadataAction`, `admin.tmdbKeyHint`) :
//! la clé tapée part au SERVEUR, qui la valide et la garde — le client n'en garde rien.
//! Sous la clé, le calcul des recommandations de tous les comptes (`fanout`, relu toutes les 4 s
//! pendant une passe) ; sous le pays, l'aperçu de ses plateformes (`preview`). Pas encore : les
//! drapeaux (une case neutre, comme CEF pendant leur chargement).
mod actions;
mod fanout;
mod flags;
mod preview;
mod region;
mod tmdb;
mod trailers;

use gpui::{AnyView, App, AppContext, Context, Entity, IntoElement, ParentElement, Render, Styled, Window, div, px};
use tentacle_client::{AdminAnswer, AdminIntent, AdminMetadataNotice, AdminMetadataPage, Client, Refused};
use tentacle_gpui_kit::components::{Button, ButtonSize, ButtonVariant, InputEvent, InputState, skeleton};
use tentacle_gpui_kit::engine::{Loadable, QueryKey, Resource};
use tentacle_gpui_kit::{bench, i18n, t, theme};

use crate::kit::{self, Header, Tone};

pub struct MetadataPage {
    page: Resource<AdminMetadataPage>,
    key: Entity<InputState>,
    reveal: bool,
    /// L'indice sur la forme de la clé tapée (`v4-token`, `format`), dit par le moteur.
    hint: Option<String>,
    form_notice: Option<AdminMetadataNotice>,
    saved_notice: Option<AdminMetadataNotice>,
    editing: bool,
    /// Le geste en cours (`test`, `save`, `testSaved`, `remove`, `region`, `allocine`).
    busy: Option<&'static str>,
    /// Le pays choisi, pas encore enregistré.
    draft: Option<String>,
    picker_open: bool,
    query: Entity<InputState>,
    region_failed: bool,
    allocine_failed: bool,
    allocine_moved: bool,
    /// L'aperçu du dernier pays lu, et le pays demandé en dernier.
    preview: Option<(String, tentacle_client::AdminRegionPreview)>,
    preview_asked: Option<String>,
}

pub fn page(window: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|cx| MetadataPage::new(window, cx)).into()
}

async fn load(client: Client) -> Result<AdminMetadataPage, Refused> {
    let locale = i18n::current_lang().code().to_owned();
    match client.ask(AdminIntent::MetadataPage { locale }).await? {
        AdminAnswer::MetadataPage(page) => Ok(*page),
        _ => Err(Refused::internal()),
    }
}

/// Le ton d'un avis du moteur (`success`, `error`, `warning`, `info`).
fn tone_of(notice: &AdminMetadataNotice) -> Tone {
    match notice.tone.as_str() {
        "success" => Tone::Success,
        "error" => Tone::Error,
        "warning" => Tone::Warning,
        _ => Tone::Info,
    }
}

fn notice_of(notice: &AdminMetadataNotice) -> gpui::Div {
    kit::notice(tone_of(notice), None, t!(&format!("adminMetadata:{}", notice.key)))
}

impl MetadataPage {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let key = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder(t!("adminMetadata:keyPlaceholder"))
                .masked(true)
        });
        cx.subscribe_in(&key, window, |page, _, event: &InputEvent, window, cx| match event {
            InputEvent::Change => page.key_changed(cx),
            InputEvent::PressEnter { .. } => page.save_key(window, cx),
            _ => {}
        })
        .detach();
        let query = cx.new(|cx| InputState::new(window, cx).placeholder(t!("adminMetadata:regionSearch")));
        cx.subscribe(&query, |_, _, event: &InputEvent, cx| {
            if let InputEvent::Change = event {
                cx.notify();
            }
        })
        .detach();
        // Une passe de calcul en cours se suit toutes les 4 s ; la boucle finit avec la page.
        Self::follow_fanout(cx);
        Self {
            page: Resource::remembered(
                cx,
                QueryKey::new("admin.metadata", &tentacle_gpui_kit::i18n::current_lang().code()),
                |page| &mut page.page,
                load,
            ),
            key,
            reveal: false,
            hint: None,
            form_notice: None,
            saved_notice: None,
            editing: false,
            busy: None,
            draft: None,
            picker_open: false,
            query,
            region_failed: false,
            allocine_failed: false,
            allocine_moved: false,
            preview: None,
            preview_asked: None,
        }
    }

    fn reload(&mut self, cx: &mut Context<Self>) {
        self.page.reload(cx, |page| &mut page.page, load);
    }
}

impl Render for MetadataPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let header = Header::new(t!("adminMetadata:title"))
            .description(t!("adminMetadata:description"))
            .render(window);
        let body = match (self.page.get().cloned(), self.page.state()) {
            (Some(data), _) => {
                let wanted = self.wanted_region(&data);
                self.want_preview(wanted, cx);
                let tmdb = self.tmdb_card(&data, cx);
                let region = self.region_card(&data, cx);
                let trailers = data.trailers.as_ref().map(|view| self.trailers_card(view, cx));
                kit::body().child(tmdb).children(trailers).child(region)
            }
            (None, Loadable::Failed(_)) => kit::notice(
                Tone::Error,
                Some(t!("adminMetadata:loadError")),
                t!("adminMetadata:loadErrorHint"),
            )
            .child(
                Button::new("metadata-retry", t!("adminMetadata:retry"))
                    .size(ButtonSize::Small)
                    .variant(ButtonVariant::Soft)
                    .on_click(cx.listener(|page, _, _, cx| page.reload(cx))),
            ),
            _ => kit::body()
                .child(skeleton("metadata-wait-1", px(620.0), px(220.0), px(18.0)))
                .child(skeleton("metadata-wait-2", px(620.0), px(220.0), px(18.0))),
        };
        div().children(bench::probe("admin.metadata")).child(header).child(body)
    }
}
