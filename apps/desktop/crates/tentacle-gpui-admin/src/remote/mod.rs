//! Admin › Accès à distance (`AdminRemoteAccessView`, `RemoteAccessPanel`) : l'état en un coup
//! d'œil (lecture seule), les ADRESSES — les seules choses à régler, mêmes routes qu'en 1.23.0
//! (`/api/admin/public-url`, `/api/admin/direct-streaming`) —, puis « En savoir plus », replié.
//! Lectures et écritures par `admin.call`. Pas encore, dans « En savoir plus » : le mandataire et
//! ses exemples, les ports de la box, la vérification depuis Internet, le guide écrit (`rapport.md`).
mod addresses;
mod modes;
mod more;
mod overview;
mod ports;
mod quick_connect;
mod tested;

use gpui::{AnyView, App, AppContext, Context, Entity, IntoElement, ParentElement, Render, Window, div, px};
use serde_json::Value;
use tentacle_client::{AdminAnswer, AdminCallMethod, AdminIntent, Client, Refused};
use tentacle_gpui_kit::components::{Button, ButtonSize, ButtonVariant, InputEvent, InputState, skeleton};
use tentacle_gpui_kit::engine::{Loadable, QueryKey, Resource};
use tentacle_gpui_kit::{bench, t};

use crate::kit::{self, Header, Tone};

/// Ce que la page lit : l'état (`/remote-access`), le lien public, la lecture directe.
#[derive(Clone)]
pub(crate) struct RemoteData {
    state: Value,
    public: Value,
    direct: Value,
}

pub struct RemotePage {
    data: Resource<RemoteData>,
    public_url: Entity<InputState>,
    private_url: Entity<InputState>,
    jellyfin_public: Entity<InputState>,
    /// La lecture directe telle que le formulaire la règle (`None` : celle du serveur).
    enabled: Option<bool>,
    /// Les réglages du serveur que montrent les champs ; d'autres, relus depuis, les remplacent.
    filled: Option<([String; 3], bool)>,
    tested: Option<Value>,
    failure: bool,
    busy: Option<&'static str>,
    more_open: bool,
    plan_b_open: bool,
    /// La connexion rapide (F-23) : ses réglages, ou rien devant un serveur d'avant.
    quick_connect: Entity<quick_connect::QuickConnectSection>,
}

pub fn page(window: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|cx| RemotePage::new(window, cx)).into()
}

pub(crate) async fn call(
    client: &Client,
    method: AdminCallMethod,
    path: &str,
    body: Option<Value>,
) -> Result<Value, Refused> {
    let intent = AdminIntent::Call {
        method,
        path: path.to_owned(),
        body,
    };
    match client.ask(intent).await? {
        AdminAnswer::Call(value) => Ok(value),
        _ => Err(Refused::internal()),
    }
}

async fn load(client: Client) -> Result<RemoteData, Refused> {
    Ok(RemoteData {
        state: call(&client, AdminCallMethod::Get, "/api/admin/remote-access", None).await?,
        public: call(&client, AdminCallMethod::Get, "/api/admin/public-url", None).await?,
        direct: call(&client, AdminCallMethod::Get, "/api/admin/direct-streaming", None).await?,
    })
}

pub(crate) fn text<'a>(value: &'a Value, pointer: &str) -> &'a str {
    value.pointer(pointer).and_then(Value::as_str).unwrap_or("")
}

impl RemotePage {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let field = |placeholder: &str, window: &mut Window, cx: &mut Context<Self>| {
            let state = cx.new(|cx| InputState::new(window, cx).placeholder(placeholder.to_owned()));
            cx.subscribe(&state, |page: &mut Self, _, event: &InputEvent, cx| {
                if let InputEvent::Change = event {
                    page.failure = false;
                    cx.notify();
                }
            })
            .detach();
            state
        };
        Self {
            data: Resource::remembered(cx, QueryKey::new("admin.remote", &()), |page| &mut page.data, load),
            public_url: field("https://tentacle.example.com", window, cx),
            private_url: field("http://192.168.1.50:8096", window, cx),
            jellyfin_public: field("https://jellyfin.example.com", window, cx),
            enabled: None,
            filled: None,
            tested: None,
            failure: false,
            busy: None,
            more_open: false,
            plan_b_open: false,
            quick_connect: quick_connect::section(cx),
        }
    }

    pub(super) fn reload(&mut self, cx: &mut Context<Self>) {
        self.data.reload(cx, |page| &mut page.data, load);
    }

    /// Les champs prennent les valeurs du serveur, à l'arrivée et quand elles changent.
    fn fill(&mut self, data: &RemoteData, window: &mut Window, cx: &mut Context<Self>) {
        let served = (
            [
                text(&data.public, "/publicUrl").to_owned(),
                text(&data.direct, "/privateUrl").to_owned(),
                text(&data.direct, "/publicUrl").to_owned(),
            ],
            data.direct.get("enabled") == Some(&Value::Bool(true)),
        );
        if self.filled.as_ref() == Some(&served) {
            return;
        }
        self.filled = Some(served.clone());
        self.enabled = None;
        let fields = [&self.public_url, &self.private_url, &self.jellyfin_public];
        for (state, value) in fields.into_iter().cloned().zip(served.0) {
            state.update(cx, |state, cx| state.set_value(value, window, cx));
        }
    }
}

impl Render for RemotePage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let header = Header::new(t!("remoteAccess:pageTitle"))
            .description(t!("remoteAccess:pageDescription"))
            .render(window);
        let body = match (self.data.get().cloned(), self.data.state()) {
            (Some(data), _) => {
                self.fill(&data, window, cx);
                kit::body()
                    .child(overview::render(&data))
                    .child(self.addresses(&data, cx))
                    .child(self.quick_connect.clone())
                    .child(self.more(cx))
            }
            (None, Loadable::Failed(_)) => kit::notice(Tone::Error, None, t!("adminServices:loadError")).child(
                Button::new("remote-retry", t!("common:retry"))
                    .size(ButtonSize::Small)
                    .variant(ButtonVariant::Soft)
                    .on_click(cx.listener(|page, _, _, cx| page.reload(cx))),
            ),
            _ => div().child(skeleton("remote-wait", px(620.0), px(320.0), px(18.0))),
        };
        div()
            .children(bench::probe("admin.remoteAccess"))
            .child(header)
            .child(body)
    }
}
