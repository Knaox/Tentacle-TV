//! Ce que les avis retiennent, et lequel se montre : en règles pures.

use super::{AdminNotice, AdminNoticeGesture, AdminNoticeIcon, AdminNoticeId, AdminNotices, STAYS_MS};
use crate::app_update::server_notice::{SERVER_NEWS_HINT, ServerNotice};
use crate::text::said::Said;

pub(super) const TMDB_HINT: &str = "tmdbKey";

/// Ce que la clé d'administration a.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum KeyTrouble {
    Revoked,
    NoRights,
    Missing,
}

/// Ce que les lectures ont appris.
#[derive(Clone, Debug, Default)]
pub(super) struct Facts {
    pub key: Option<KeyTrouble>,
    pub outdated: Option<ServerNotice>,
    /// La clé TMDB manque, et ce compte n'a pas masqué l'avis.
    pub tmdb_missing: bool,
    pub news: Option<ServerNotice>,
    /// Les rappels que ce serveur sait retenir.
    pub known_hints: Vec<&'static str>,
}

/// Un rappel du compte à écrire.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct HintOrder {
    pub hint: &'static str,
    pub dismissed: bool,
    pub mark: Option<String>,
}

#[derive(Default)]
pub(super) struct Held {
    turn: u64,
    settled: bool,
    silent: Vec<AdminNoticeId>,
    facts: Facts,
    /// Fermés pendant ce lancement.
    closed: Vec<AdminNoticeId>,
    /// Masqué à l'instant, et ce qu'on en dit.
    confirming: Option<(AdminNoticeId, Said)>,
}

fn said(key: &str) -> Said {
    Said::key(format!("notices:{key}"))
}

fn hint_of(id: AdminNoticeId) -> Option<&'static str> {
    match id {
        AdminNoticeId::TmdbKey => Some(TMDB_HINT),
        AdminNoticeId::ServerNews => Some(SERVER_NEWS_HINT),
        AdminNoticeId::AdminKey | AdminNoticeId::ServerUpdate => None,
    }
}

fn dismissed_words(id: AdminNoticeId) -> Said {
    said(match id {
        AdminNoticeId::ServerNews => "serverNewsDismissed",
        _ => "tmdbKeyDismissed",
    })
}

impl Held {
    /// Une autre session, ou la même relue : les avis fermés le restent.
    pub fn restart(&mut self, silent: Vec<AdminNoticeId>) -> u64 {
        self.turn += 1;
        self.settled = false;
        self.silent = silent;
        self.facts = Facts::default();
        self.confirming = None;
        self.turn
    }

    pub fn learn(&mut self, turn: u64, facts: Facts) -> bool {
        if turn != self.turn {
            return false;
        }
        self.facts = facts;
        self.settled = true;
        true
    }

    pub fn give_up(&mut self, turn: u64) -> bool {
        turn == self.turn && !std::mem::replace(&mut self.settled, true)
    }

    /// Le premier par rang, parmi ceux qui ont une raison d'être.
    fn first(&self) -> Option<AdminNoticeId> {
        use AdminNoticeId as N;
        let facts = &self.facts;
        let ranked = [
            (N::AdminKey, facts.key.is_some()),
            (N::ServerUpdate, facts.outdated.is_some()),
            (N::TmdbKey, facts.tmdb_missing),
            (N::ServerNews, facts.news.is_some()),
        ];
        let open = |id: &N| !self.closed.contains(id) && !self.silent.contains(id);
        ranked
            .into_iter()
            .find(|(id, active)| *active && open(id))
            .map(|(id, _)| id)
    }

    fn compose(&self, id: AdminNoticeId) -> Option<AdminNotice> {
        use AdminNoticeId as N;
        let known = hint_of(id).is_some_and(|hint| self.facts.known_hints.contains(&hint));
        let made = |icon, title: &str, lines: Vec<Said>, label: &str, path: &str, dismiss: &str| {
            let blocking = hint_of(id).is_none();
            AdminNotice {
                id,
                icon,
                blocking,
                confirms: false,
                title: Some(said(title)),
                lines,
                label: said(label),
                path: Some(path.to_owned()),
                dismiss: known.then(|| said(dismiss)),
                stays_ms: (!blocking).then_some(STAYS_MS),
            }
        };
        let server = |notice: &ServerNotice, name: &str, dismiss: &str| {
            let text = said(&format!("{name}Text"))
                .with("server", notice.server.as_str())
                .with("required", notice.required.as_str());
            let title = format!("{name}Title");
            made(
                AdminNoticeIcon::Server,
                &title,
                vec![text],
                "serverUpdateHow",
                &notice.action_path,
                dismiss,
            )
        };
        Some(match id {
            N::AdminKey => {
                let cause = match self.facts.key? {
                    KeyTrouble::Revoked => "adminKeyRevoked",
                    KeyTrouble::NoRights => "adminKeyNoRights",
                    KeyTrouble::Missing => "adminKeyMissing",
                };
                let lines = vec![said(cause), said("adminKeyImpact")];
                made(
                    AdminNoticeIcon::Key,
                    "adminKeyTitle",
                    lines,
                    "adminKeyFix",
                    "/admin/services#jellyfin",
                    "",
                )
            }
            N::ServerUpdate => server(self.facts.outdated.as_ref()?, "serverUpdate", ""),
            N::ServerNews => server(self.facts.news.as_ref()?, "serverNews", "serverNewsDismiss"),
            N::TmdbKey => {
                let lines = vec![said("tmdbKeyText")];
                // La carte TMDB et son champ (l'ancre que lit la page Métadonnées du web).
                let path = "/admin/metadata#tmdb";
                made(
                    AdminNoticeIcon::Key,
                    "tmdbKeyTitle",
                    lines,
                    "tmdbKeyAdd",
                    path,
                    "dismissForGood",
                )
            }
        })
    }

    pub fn view(&self) -> AdminNotices {
        let notice = match &self.confirming {
            Some((id, words)) => Some(AdminNotice {
                id: *id,
                icon: AdminNoticeIcon::Check,
                blocking: false,
                confirms: true,
                title: None,
                lines: vec![words.clone()],
                label: said("undo"),
                path: None,
                dismiss: None,
                stays_ms: Some(STAYS_MS),
            }),
            None => self.first().and_then(|id| self.compose(id)),
        };
        AdminNotices {
            notice,
            settled: self.settled,
        }
    }

    pub fn act(&mut self, gesture: AdminNoticeGesture) -> Option<HintOrder> {
        let confirming = self.confirming.as_ref().map(|(id, _)| *id);
        let id = confirming.or_else(|| self.first())?;
        let mark = self.facts.news.as_ref().and_then(|news| news.mark.clone());
        let mark = mark.filter(|_| id == AdminNoticeId::ServerNews);
        let order = |hint, dismissed| HintOrder {
            hint,
            dismissed,
            mark: mark.filter(|_| dismissed),
        };
        match gesture {
            AdminNoticeGesture::Close => {
                self.confirming = None;
                self.closed.push(id);
                None
            }
            AdminNoticeGesture::Dismiss if confirming.is_none() => {
                let hint = hint_of(id)?;
                self.confirming = Some((id, dismissed_words(id)));
                Some(order(hint, true))
            }
            AdminNoticeGesture::Undo if confirming.is_some() => {
                self.confirming = None;
                Some(order(hint_of(id)?, false))
            }
            AdminNoticeGesture::Dismiss | AdminNoticeGesture::Undo => None,
        }
    }

    /// Le serveur n'a pas retenu le masquage : l'avis le dit.
    pub fn not_kept(&mut self) {
        if let Some((_, words)) = &mut self.confirming {
            *words = Said::key("errors:titleAction");
        }
    }
}
