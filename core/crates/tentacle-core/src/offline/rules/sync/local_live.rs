//! Une lecture LOCALE (un titre gardé, lu sur le disque) dit au serveur ce qu'un flux lui dirait —
//! vague 4M, M-12 et M-13 : début, battement, saut, arrêt partent EN DIRECT quand le serveur
//! répond ; la file durable du moteur (`report_queue`) garde toujours la dernière position, pour
//! le jour où il ne répond pas.
//!
//! Deux règles :
//! - `live_stop_settles_queue` : à la fin d'une lecture locale, si Jellyfin a pris son DÉBUT (il y a
//!   posé la date du visionnage et compté la lecture) ET son ARRÊT (la position finale et le « vu »,
//!   ses propres seuils, comme pour un flux), il sait tout : les rapports de ce titre encore en file
//!   sont SOLDÉS, jamais rejoués — les rejouer compterait une lecture de plus (`PlayedItems`) et
//!   poserait une reprise que Jellyfin a refusée (sous `MinResumePct`). Un début refusé (lecture
//!   commencée hors ligne, réseau revenu pendant) ou un arrêt refusé laisse la file : elle repart
//!   comme une lecture hors ligne, avec la date réelle du visionnage.
//! - `ResyncTrigger` : QUAND vider la file vers le serveur — au premier moment en ligne de la vie de
//!   l'app, puis après chaque passage hors ligne, jamais pendant une lecture ni dans les 5 s d'un
//!   tour. Un passage hors ligne reste DÛ tant qu'aucun tour ne l'a soldé : le réseau revenu pendant
//!   une lecture n'efface plus la dette (avant la 4M, le retour pendant la lecture remettait le
//!   drapeau à zéro, et la file attendait le lancement suivant).

/// Le délai de garde entre deux tours déclenchés par la connectivité (`RECONNECT_DEBOUNCE_MS`).
pub const RESYNC_DEBOUNCE_MS: i64 = 5_000;

/// Les rapports en direct d'une lecture locale soldent-ils sa file ? Seulement si Jellyfin a pris son
/// début (`started`) ET son arrêt (`stopped`).
pub fn live_stop_settles_queue(started: bool, stopped: bool) -> bool {
    started && stopped
}

/// Ce que la vue de la connectivité dit à cet instant, pour le déclencheur.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ResyncFacts {
    /// Le serveur répond, et le mode hors ligne manuel est coupé.
    pub online: bool,
    /// Hors ligne (manuel, ou serveur confirmé injoignable). « Pas encore sondé » n'est ni l'un ni
    /// l'autre.
    pub offline: bool,
    /// Une session, et le moteur installé.
    pub signed_in: bool,
    /// Une lecture est à l'écran (le moteur ne resynchronise jamais pendant une lecture).
    pub playing: bool,
}

/// Le déclencheur du drain de la file, tenu par l'hôte (une instance pour la vie de l'app).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ResyncTrigger {
    /// Un tour est dû : le premier de la vie de l'app, ou un passage hors ligne pas encore soldé.
    owed: bool,
    /// Le dernier tour lancé (ms, horloge de l'hôte).
    last_at: Option<i64>,
}

impl Default for ResyncTrigger {
    fn default() -> Self {
        Self::new()
    }
}

impl ResyncTrigger {
    /// Au lancement, un tour est dû (« au premier moment en ligne »).
    pub const fn new() -> Self {
        Self {
            owed: true,
            last_at: None,
        }
    }

    /// La connectivité a changé : faut-il lancer un tour MAINTENANT ? Un tour lancé solde la dette.
    pub fn observe(&mut self, facts: ResyncFacts, now_ms: i64) -> bool {
        if facts.offline {
            self.owed = true;
            return false;
        }
        let calm = self.last_at.is_none_or(|at| now_ms - at >= RESYNC_DEBOUNCE_MS);
        if !(facts.online && facts.signed_in && !facts.playing && self.owed && calm) {
            return false;
        }
        self.owed = false;
        self.last_at = Some(now_ms);
        true
    }

    /// Un tour est-il encore dû ?
    pub fn owed(&self) -> bool {
        self.owed
    }
}
