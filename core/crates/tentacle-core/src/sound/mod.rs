//! QUI COUPE LE SON, QUI LE REND — une seule règle, pour la musique comme pour un film.
//!
//! La règle de Damien (28/12) :
//! - une AUTRE APP joue un son (Instagram, YouTube) : pause, jusqu'à ce qu'on appuie sur « Lecture ». Ces apps rendent le
//!   son entre deux vidéos : reprendre alors, c'était relancer la musique toute seule ;
//! - un APPEL, une alarme, l'assistant : pause, puis reprise dès que le système rend le son, si l'on jouait ;
//! - la sortie s'en va (casque débranché, enceinte coupée) : pause, et rien ne repart seul ;
//! - la pause voulue de quelqu'un pendant la coupure l'emporte : la fin d'un appel ne relance plus rien.
//!
//! Le partage du travail : le lecteur de l'appareil se tait TOUT DE SUITE — un appel n'attend personne — et dit ici les
//! FAITS (`SoundFact`), sans en tirer de conclusion. Chaque lecteur garde une veille (`SoundWatch`) ; il lui donne chaque
//! fait et suit son verdict, et l'oublie (`forget`) à chaque geste. PUR.
//!
//! Aucun système ne nomme qui coupe. iOS ne le dit pas : on le déduit d'où l'on est (`AppPlace`) — app devant, ou téléphone
//! verrouillé, aucune autre app ne peut se mettre à jouer, c'est donc le système. Android liste ce qui sonne avec son
//! usage : un son de média venu d'ailleurs arrive en second fait (`OtherMedia`).

#[cfg(test)]
mod tests;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Où est l'app quand on la coupe (l'iPhone et l'iPad).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "sound/", rename = "SoundAppPlace")]
pub struct AppPlace {
    /// L'app est devant.
    pub in_front: bool,
    /// Le téléphone est verrouillé.
    pub locked: bool,
    /// Une autre app est à côté d'elle sur l'écran (iPad).
    pub shared_screen: bool,
}

/// Ce que le système fait au son, tel que le natif le voit. Il a DÉJÀ mis le son en pause quand il le dit.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "fact", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export, export_to = "sound/", rename = "SoundFact")]
pub enum SoundFact {
    /// Le son est coupé.
    Cut {
        /// Il ne sera pas rendu (Android, `AUDIOFOCUS_LOSS`) : une autre app l'a pris.
        #[serde(default)]
        for_good: bool,
        /// Le système l'annonce en retard, parce que l'app dormait (iOS, `appWasSuspended`) : rien ne dit ce qui s'est passé.
        #[serde(default)]
        late: bool,
        /// Où est l'app ; absent : ce système dira lui-même si une autre app joue (`OtherMedia`).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        place: Option<AppPlace>,
    },
    /// Pendant la coupure, une autre app joue un son de média ou de jeu.
    OtherMedia,
    /// Le système rend le son. `may_resume` : il propose de reprendre (iOS, `shouldResume` ; toujours vrai sur Android).
    Back { may_resume: bool },
    /// La sortie s'en est allée : casque débranché, enceinte coupée.
    OutputLost,
}

/// Ce que le lecteur en fait.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "sound/", rename = "SoundVerdict")]
pub enum SoundVerdict {
    Nothing,
    /// En pause : le son l'est déjà, l'écran le montre.
    Pause,
    /// Reprendre là où l'on en était.
    Resume,
}

/// La veille d'un lecteur : une reprise est-elle due ?
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SoundWatch {
    due: bool,
}

impl SoundWatch {
    /// Un fait du système. `playing` : le lecteur jouait, ou allait jouer, juste avant.
    pub fn hear(&mut self, playing: bool, fact: SoundFact) -> SoundVerdict {
        match fact {
            SoundFact::Cut { for_good, late, place } => {
                // Coupé une seconde fois avant d'avoir repris (une alarme pendant un appel) : la reprise reste due.
                self.due = (playing || self.due) && !for_good && !late && place.is_none_or(AppPlace::only_the_system);
                pause_if(playing)
            }
            SoundFact::OtherMedia => {
                self.due = false;
                SoundVerdict::Nothing
            }
            SoundFact::Back { may_resume } => {
                if std::mem::take(&mut self.due) && may_resume {
                    SoundVerdict::Resume
                } else {
                    SoundVerdict::Nothing
                }
            }
            SoundFact::OutputLost => {
                self.due = false;
                pause_if(playing)
            }
        }
    }

    /// Quelqu'un a touché à la lecture (lecture, pause, un autre titre, l'arrêt) : plus rien n'est dû.
    pub fn forget(&mut self) {
        self.due = false;
    }

    /// Une reprise est due : la coupure finira peut-être.
    pub fn is_due(&self) -> bool {
        self.due
    }
}

impl AppPlace {
    /// D'où l'on est, aucune autre app ne peut s'être mise à jouer. Dans le doute (on est dans une autre app, ou à côté
    /// d'elle), la musique attend.
    fn only_the_system(self) -> bool {
        self.locked || (self.in_front && !self.shared_screen)
    }
}

fn pause_if(playing: bool) -> SoundVerdict {
    if playing {
        SoundVerdict::Pause
    } else {
        SoundVerdict::Nothing
    }
}
