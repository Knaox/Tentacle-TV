//! L'ALÉATOIRE RETENU PAR PLAYLIST (D-49, décision de Damien du 23/11 — CEF ne le retient pas) :
//! l'aléatoire allumé dans une playlist y reste, même après la fermeture complète de l'app ;
//! relancer un titre de cette playlist (ou « Lecture ») reprend en aléatoire. Éteint dans la
//! playlist, il y reste éteint. Toutes les plateformes : la règle vit dans la porte du lecteur
//! (`octave.player`, bureau) et dans le geste vivant de la file (`octave.liveGesture`, mobile, TV).
//!
//! - Seules les PLAYLISTS (et « Titres likés ») le retiennent. Un album, un artiste, un mix gardent
//!   la règle de CEF (l'aléatoire en cours continue).
//! - Une playlist JAMAIS jouée garde, elle aussi, la règle de CEF ; dès qu'on y lance ou y bascule
//!   l'aléatoire, son état est retenu (allumé ou éteint) et c'est lui qui revient.
//! - Gardé dans la base de l'APPAREIL (`octave_shuffle_memory`), par compte ; 500 playlists au plus.

use rusqlite::params;

use crate::context::CoreContext;
use crate::octave::queue::{QueueGesture, queue_context_kind};
use crate::octave::state::OctaveState;
use crate::storage::{DomainMigrations, Migration, Storage, StorageError};

/// Au plus autant de playlists retenues par compte (les plus anciennes partent).
const REMEMBERED_MAX: i64 = 500;

pub const MIGRATIONS: DomainMigrations = DomainMigrations {
    domain: "octave",
    migrations: &[Migration {
        version: 1,
        name: "shuffle_memory",
        sql: "CREATE TABLE octave_shuffle_memory (
                  user_id TEXT NOT NULL,
                  context_id TEXT NOT NULL,
                  shuffle INTEGER NOT NULL,
                  set_at INTEGER NOT NULL,
                  PRIMARY KEY (user_id, context_id)
              ) STRICT;",
    }],
};

/// Ce contexte retient-il son aléatoire ? Une playlist, ou « Titres likés ».
pub fn remembers(context_id: Option<&str>) -> bool {
    matches!(queue_context_kind(context_id), "playlist" | "liked")
}

/// L'aléatoire d'un lancement dans un contexte qui retient : celui retenu ; jamais joué, la règle de
/// CEF (`None` : l'aléatoire en cours continue).
pub fn launch_shuffle(remembered: Option<bool>) -> Option<bool> {
    remembered
}

/// La base est-elle à réécrire après un geste ? Seulement si l'état diffère de ce qu'elle retient.
pub fn needs_write(remembered: Option<bool>, shuffle: bool) -> bool {
    remembered != Some(shuffle)
}

/// Le contexte qu'un geste de file LANCE (`Some(None)` : un lancement sans contexte).
pub fn launched_by(gesture: &QueueGesture) -> Option<Option<&str>> {
    match gesture {
        QueueGesture::Launch { context_id, .. } => Some(context_id.as_deref()),
        _ => None,
    }
}

/// Ce geste de file peut-il changer l'aléatoire ou le contexte (la base suit) ?
pub fn moves_shuffle(gesture: &QueueGesture) -> bool {
    matches!(gesture, QueueGesture::SetShuffle { .. } | QueueGesture::Launch { .. })
}

/// L'aléatoire retenu pour cette playlist de ce compte (`None` : jamais jouée).
pub fn read(storage: &Storage, user_id: &str, context_id: &str) -> Result<Option<bool>, StorageError> {
    storage.run(|db| {
        let mut statement =
            db.prepare("SELECT shuffle FROM octave_shuffle_memory WHERE user_id = ?1 AND context_id = ?2")?;
        let mut rows = statement.query(params![user_id, context_id])?;
        Ok(match rows.next()? {
            Some(row) => Some(row.get::<_, i64>(0)? != 0),
            None => None,
        })
    })
}

/// Retient l'aléatoire (allumé ou éteint) de cette playlist.
pub fn write(
    storage: &Storage,
    now_ms: i64,
    user_id: &str,
    context_id: &str,
    shuffle: bool,
) -> Result<(), StorageError> {
    storage.transaction(|db| {
        db.execute(
            "INSERT INTO octave_shuffle_memory (user_id, context_id, shuffle, set_at) VALUES (?1, ?2, ?3, ?4)
             ON CONFLICT (user_id, context_id) DO UPDATE SET shuffle = excluded.shuffle, set_at = excluded.set_at",
            params![user_id, context_id, i64::from(shuffle), now_ms],
        )?;
        db.execute(
            "DELETE FROM octave_shuffle_memory WHERE user_id = ?1 AND rowid NOT IN (
                 SELECT rowid FROM octave_shuffle_memory WHERE user_id = ?1 ORDER BY set_at DESC LIMIT ?2
             )",
            params![user_id, REMEMBERED_MAX],
        )?;
        Ok(())
    })
}

/// La mémoire est-elle à l'œuvre ? Une séance (le compte) et pas la trace de CEF.
fn active(context: &CoreContext) -> Option<String> {
    let off = context.read_state(|octave: &OctaveState| octave.shuffle_memory_off);
    if off {
        return None;
    }
    context.session.user_id()
}

/// L'aléatoire à poser AVANT le lancement de `context_id` (`None` : pas un contexte qui retient,
/// pas de séance, ou base indisponible — la règle d'avant).
pub fn before_launch(context: &CoreContext, context_id: Option<&str>) -> Option<bool> {
    let context_id = context_id.filter(|id| remembers(Some(id)))?;
    let user_id = active(context)?;
    let remembered = read(&context.storage, &user_id, context_id).ok()?;
    launch_shuffle(remembered)
}

/// Après un geste qui a pu changer l'aléatoire ou le contexte : la base suit la file.
pub fn after_gesture(context: &CoreContext, context_id: Option<&str>, shuffle: bool) {
    let Some(context_id) = context_id.filter(|id| remembers(Some(id))) else {
        return;
    };
    let Some(user_id) = active(context) else {
        return;
    };
    let Ok(remembered) = read(&context.storage, &user_id, context_id) else {
        return;
    };
    if needs_write(remembered, shuffle) {
        let _ = write(&context.storage, context.now_ms(), &user_id, context_id, shuffle);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seules_les_playlists_et_les_likes_retiennent() {
        assert!(remembers(Some("playlist:abc")));
        assert!(remembers(Some("liked")));
        assert!(remembers(Some("playlist:liked")));
        assert!(!remembers(Some("album:abc")));
        assert!(!remembers(Some("artist:abc")));
        assert!(!remembers(Some("playlist:")));
        assert!(!remembers(None));
    }

    #[test]
    fn une_playlist_jamais_jouee_garde_la_regle_de_cef() {
        assert_eq!(launch_shuffle(None), None);
        assert_eq!(launch_shuffle(Some(true)), Some(true));
        assert_eq!(launch_shuffle(Some(false)), Some(false));
    }

    #[test]
    fn la_base_ne_s_ecrit_que_si_l_etat_change() {
        assert!(!needs_write(Some(true), true));
        assert!(!needs_write(Some(false), false));
        assert!(needs_write(None, false));
        assert!(needs_write(Some(false), true));
        assert!(needs_write(Some(true), false));
    }
}
