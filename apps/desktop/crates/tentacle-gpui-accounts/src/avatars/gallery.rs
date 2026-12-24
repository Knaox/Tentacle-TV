//! L'état de la galerie et ses gestes : le personnage désigné, celui qu'on survole, l'envoi.
use gpui::{Context, PathPromptOptions, SharedString, Task, Window};
use tentacle_client::{
    AccountsAnswer, AccountsIntent, AvatarTroupe, AvatarsAnswer, AvatarsIntent, Client, DirectAccountsIntent,
};
use tentacle_gpui_kit::components::{modal, toast};
use tentacle_gpui_kit::engine::{self, QueryKey, Refused, Resource};
use tentacle_gpui_kit::{activity, session, t};

use super::assets::{base64, picked_type, portrait};

/// Pourquoi la galerie s'ouvre.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GalleryMode {
    /// « Changer la photo ».
    Change,
    /// L'invitation unique (compte sans photo) : « Choisissez votre personnage ».
    Invite,
}

/// La troupe ne change pas pendant la vie de l'app.
const FRESH: std::time::Duration = std::time::Duration::from_secs(3600);

async fn troupe(client: Client) -> Result<AvatarTroupe, Refused> {
    match client.ask(AccountsIntent::Avatars(AvatarsIntent::Avatars)).await? {
        AccountsAnswer::Avatars(AvatarsAnswer::Avatars(troupe)) => Ok(*troupe),
        _ => Err(Refused::internal()),
    }
}

/// Le survol d'une tuile, et le nombre de ses bascules (son animation rejoue à chacune).
#[derive(Clone, Default)]
pub(super) struct Hovered {
    pub id: Option<SharedString>,
    /// La tuile qu'on vient de quitter (elle se repose en mouvement).
    pub left: Option<SharedString>,
    pub flips: usize,
}

pub struct Gallery {
    pub(super) mode: GalleryMode,
    pub(super) troupe: Resource<AvatarTroupe>,
    /// Le personnage désigné (un clic) ; un second clic, ou « Choisir », l'envoie.
    pub(super) chosen: Option<SharedString>,
    pub(super) hovered: Hovered,
    /// Le personnage présenté au pied (le premier à l'ouverture — le focus du web —, puis celui
    /// qu'on survole ; quitter une tuile le retire).
    pub(super) preview: Option<SharedString>,
    /// Le premier personnage a été présenté (une fois, quand la troupe arrive).
    pub(super) presented: bool,
    pub(super) scroll: gpui::ScrollHandle,
    pub(super) busy: bool,
    /// Le nom du compte (son initiale au pied tant qu'aucun personnage n'est présenté).
    pub(super) account_name: SharedString,
    sending: Option<Task<()>>,
}

impl Gallery {
    pub fn new(mode: GalleryMode, _: &mut Window, cx: &mut Context<Self>) -> Self {
        Self {
            mode,
            troupe: Resource::cached(
                cx,
                QueryKey::new("avatars.troupe", &()),
                FRESH,
                |view| &mut view.troupe,
                troupe,
            ),
            chosen: None,
            hovered: Hovered::default(),
            preview: None,
            presented: false,
            scroll: gpui::ScrollHandle::new(),
            busy: false,
            account_name: session::view(cx).map(|view| view.user_name).unwrap_or_default().into(),
            sending: None,
        }
    }

    pub(super) fn hover(&mut self, id: &SharedString, on: bool, cx: &mut Context<Self>) {
        let next = on.then(|| id.clone());
        // La sortie d'une tuile déjà quittée pour une autre ne change rien.
        if !on && self.hovered.id.as_ref() != Some(id) {
            return;
        }
        self.preview = next.clone();
        if self.hovered.id != next {
            self.hovered = Hovered {
                left: self.hovered.id.take(),
                id: next,
                flips: self.hovered.flips + 1,
            };
            cx.notify();
        }
    }

    /// La tuile qu'on vient de quitter.
    pub(super) fn last_left(&self, id: &SharedString) -> bool {
        self.hovered.left.as_ref() == Some(id)
    }

    /// Un clic : désigne ; un second sur le même : l'envoie.
    pub(super) fn choose(&mut self, id: SharedString, cx: &mut Context<Self>) {
        if self.busy {
            return;
        }
        if self.chosen.as_ref() == Some(&id) {
            self.apply(cx);
        } else {
            self.chosen = Some(id);
            cx.notify();
        }
    }

    /// « Choisir … » : le portrait du personnage désigné part comme photo du compte.
    pub(super) fn apply(&mut self, cx: &mut Context<Self>) {
        let Some(bytes) = self.chosen.as_ref().and_then(|id| portrait(id)) else {
            return;
        };
        self.send(bytes.to_vec(), "image/webp", cx);
    }

    /// « Importer une photo » : le sélecteur de fichiers du système, puis l'envoi.
    pub(super) fn import(&mut self, cx: &mut Context<Self>) {
        if self.busy {
            return;
        }
        let picked = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: None,
        });
        self.sending = Some(cx.spawn(async move |view, cx| {
            let Ok(Ok(Some(paths))) = picked.await else { return };
            let Some(path) = paths.into_iter().next() else { return };
            let name = path
                .file_name()
                .map(|name| name.to_string_lossy().into_owned())
                .unwrap_or_default();
            let read = cx
                .background_executor()
                .spawn(async move { std::fs::read(path).ok() })
                .await;
            let _ = view.update(cx, |view, cx| match (read, picked_type(&name)) {
                (Some(bytes), Some(content_type)) => view.send(bytes, content_type, cx),
                _ => toast::failed(cx, t!("profile:avatarUpdateFailed")),
            });
        }));
    }

    fn send(&mut self, bytes: Vec<u8>, content_type: &'static str, cx: &mut Context<Self>) {
        if self.busy {
            return;
        }
        self.busy = true;
        cx.notify();
        let client = engine::client(cx);
        self.sending = Some(cx.spawn(async move |view, cx| {
            let _flight = activity::track();
            let intent = AvatarsIntent::AvatarUpload {
                image: base64(&bytes),
                content_type: content_type.to_owned(),
            };
            let sent = matches!(
                client.ask(AccountsIntent::Avatars(intent)).await,
                Ok(AccountsAnswer::Avatars(AvatarsAnswer::AvatarUpload(_)))
            );
            if sent {
                // Le compte de l'appareil relu : sa nouvelle étiquette (sans serveur).
                let _ = client
                    .ask(AccountsIntent::Direct(DirectAccountsIntent::DirectRefresh))
                    .await;
            }
            let _ = view.update(cx, |view, cx| {
                view.busy = false;
                toast::show(
                    cx,
                    if sent {
                        t!("profile:avatarUpdated")
                    } else {
                        t!("profile:avatarUpdateFailed")
                    },
                );
                if sent {
                    modal::close(cx);
                    // L'offre relue : la barre, le menu et Octave montrent la nouvelle photo. Le moteur
                    // a retenu l'étiquette que l'envoi a rendue (`accounts/avatars/posted.rs`) : elle
                    // prime sur la liste du serveur ou l'annuaire du direct, qui la tiennent d'un cache.
                    crate::profiles::offer::refresh(cx);
                }
                cx.notify();
            });
        }));
    }
}
