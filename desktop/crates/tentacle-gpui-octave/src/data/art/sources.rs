//! La règle des adresses de pochettes, sans GPUI ni moteur : ce qui est connu, ce qui attend le
//! prochain lot, ce qui vole, et de quelle séance (`generation`) vient une réponse.

use std::collections::{HashMap, HashSet};
use std::time::Duration;

/// Le premier nouvel essai d'un lot refusé ; il double à chaque refus de suite.
const RETRY_FIRST: Duration = Duration::from_millis(500);
/// Jamais plus long : une séance revenue retrouve ses pochettes en 30 s au plus.
const RETRY_MAX: Duration = Duration::from_secs(30);

#[derive(Default)]
pub(super) struct ArtSources {
    known: HashMap<String, String>,
    pending: HashSet<String>,
    in_flight: HashSet<String>,
    /// Un lot est parti pour cette image : les adresses suivantes attendent le prochain.
    scheduled: bool,
    /// Un nouvel essai est déjà programmé (lot refusé).
    retry_armed: bool,
    /// La séance des adresses gardées : chaque oubli l'avance, une réponse d'avant est jetée.
    generation: u64,
    /// Refus de suite (le délai du prochain essai en dépend).
    failures: u32,
}

/// Ce qu'une réponse a changé.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct Outcome {
    /// Des adresses sont arrivées : les vues se redessinent.
    pub arrived: bool,
    /// Un nouvel essai, dans ce délai.
    pub retry_in: Option<Duration>,
}

/// Une adresse que le chargeur d'images sait joindre : absolue, avec son schéma (`http`, `https`,
/// `file`, `data`…). Un chemin du serveur (`/api/music/artwork/…`) n'en est pas une.
pub(super) fn displayable(url: &str) -> bool {
    url.split_once(':').is_some_and(|(scheme, _)| {
        !scheme.is_empty() && scheme.chars().all(|c| c.is_ascii_alphanumeric() || "+.-".contains(c))
    })
}

fn backoff(failures: u32) -> Duration {
    let factor = 1u32 << failures.saturating_sub(1).min(8);
    (RETRY_FIRST * factor).min(RETRY_MAX)
}

impl ArtSources {
    /// L'adresse affichable si elle est connue ; sinon elle attend un lot. Le booléen : un lot est à
    /// programmer maintenant.
    pub fn resolve(&mut self, url: &str) -> (Option<String>, bool) {
        if url.is_empty() {
            return (None, false);
        }
        if let Some(shown) = self.known.get(url) {
            return (Some(shown.clone()), false);
        }
        if self.in_flight.contains(url) || !self.pending.insert(url.to_owned()) {
            return (None, false);
        }
        let schedule = !self.scheduled;
        self.scheduled = true;
        (None, schedule)
    }

    /// Le lot à demander maintenant, et la séance qui le demande.
    pub fn take_batch(&mut self) -> Option<(u64, Vec<String>)> {
        self.scheduled = false;
        if self.pending.is_empty() {
            return None;
        }
        let urls: Vec<String> = self.pending.drain().collect();
        self.in_flight.extend(urls.iter().cloned());
        Some((self.generation, urls))
    }

    /// Le lot programmé n'a pas pu partir (moteur absent) : la prochaine adresse le reprogramme.
    pub fn unschedule(&mut self) {
        self.scheduled = false;
    }

    /// Le moteur a répondu pour ce lot.
    pub fn accept(&mut self, generation: u64, urls: &[String], shown: Vec<String>) -> Outcome {
        if generation != self.generation {
            return Outcome {
                arrived: false,
                retry_in: None,
            };
        }
        self.failures = 0;
        let mut arrived = false;
        let mut waiting = false;
        let mut shown = shown.into_iter();
        for url in urls {
            self.in_flight.remove(url);
            match shown.next() {
                Some(shown) if displayable(&shown) => {
                    self.known.insert(url.clone(), shown);
                    arrived = true;
                }
                // Rendue sans séance prête (ou réponse trop courte) : redemandée plus tard.
                _ => {
                    self.pending.insert(url.clone());
                    waiting = true;
                }
            }
        }
        if waiting {
            self.failures += 1;
        }
        Outcome {
            arrived,
            retry_in: waiting.then(|| self.arm_retry()).flatten(),
        }
    }

    /// Le moteur a refusé ce lot (séance en cours de changement, moteur occupé…).
    pub fn refuse(&mut self, generation: u64, urls: &[String]) -> Outcome {
        if generation != self.generation {
            return Outcome {
                arrived: false,
                retry_in: None,
            };
        }
        for url in urls {
            self.in_flight.remove(url);
            self.pending.insert(url.clone());
        }
        self.failures += 1;
        Outcome {
            arrived: false,
            retry_in: self.arm_retry(),
        }
    }

    fn arm_retry(&mut self) -> Option<Duration> {
        if self.retry_armed {
            return None;
        }
        self.retry_armed = true;
        Some(backoff(self.failures))
    }

    /// Le nouvel essai programmé part.
    pub fn retry_fired(&mut self) {
        self.retry_armed = false;
    }

    /// La séance change : rien de gardé ne vaut plus, et ce qui vole sera jeté à son retour.
    pub fn forget(&mut self) {
        self.generation += 1;
        self.known.clear();
        self.pending.clear();
        self.in_flight.clear();
        self.failures = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ART: &str = "/api/music/artwork/a?tag=t";
    const SHOWN: &str = "http://192.0.2.1:3001/api/music/artwork/a?tag=t&ApiKey=jeton";

    fn asked(sources: &mut ArtSources) -> (u64, Vec<String>) {
        assert_eq!(sources.resolve(ART), (None, true));
        sources.take_batch().expect("un lot")
    }

    #[test]
    fn une_adresse_arrivee_est_gardee_et_ne_se_redemande_plus() {
        let mut sources = ArtSources::default();
        let (generation, urls) = asked(&mut sources);
        assert_eq!(sources.resolve(ART), (None, false), "en vol : pas de second lot");
        let outcome = sources.accept(generation, &urls, vec![SHOWN.to_owned()]);
        assert_eq!(
            outcome,
            Outcome {
                arrived: true,
                retry_in: None
            }
        );
        assert_eq!(sources.resolve(ART), (Some(SHOWN.to_owned()), false));
    }

    #[test]
    fn la_reponse_d_une_seance_precedente_est_jetee() {
        // D-48 : changer de profil pendant qu'un lot vole — l'ancien jeton ne revient jamais.
        let mut sources = ArtSources::default();
        let (old, urls) = asked(&mut sources);
        sources.forget();
        let outcome = sources.accept(old, &urls, vec![SHOWN.to_owned()]);
        assert!(!outcome.arrived);
        assert_eq!(sources.resolve(ART), (None, true), "redemandée pour la séance nouvelle");
        let (new, _) = sources.take_batch().expect("un lot");
        assert_ne!(new, old);
    }

    #[test]
    fn un_chemin_relatif_n_est_jamais_garde_et_se_redemande() {
        // D-48 : sans séance prête, le moteur rendait le chemin tel quel ; il était gardé pour toujours.
        let mut sources = ArtSources::default();
        let (generation, urls) = asked(&mut sources);
        let outcome = sources.accept(generation, &urls, vec![ART.to_owned()]);
        assert_eq!(outcome.retry_in, Some(RETRY_FIRST));
        assert_eq!(sources.resolve(ART), (None, false), "attend le nouvel essai");
        sources.retry_fired();
        let (generation, urls) = sources.take_batch().expect("redemandée");
        sources.accept(generation, &urls, vec![SHOWN.to_owned()]);
        assert_eq!(sources.resolve(ART).0.as_deref(), Some(SHOWN));
    }

    #[test]
    fn un_lot_refuse_se_redemande_avec_un_delai_croissant_et_borne() {
        let mut sources = ArtSources::default();
        let mut delays = Vec::new();
        let (mut generation, mut urls) = asked(&mut sources);
        for _ in 0..10 {
            delays.push(sources.refuse(generation, &urls).retry_in.expect("un nouvel essai"));
            sources.retry_fired();
            (generation, urls) = sources.take_batch().expect("redemandée");
        }
        assert_eq!(delays[0], Duration::from_millis(500));
        assert_eq!(delays[1], Duration::from_secs(1));
        assert_eq!(delays[2], Duration::from_secs(2));
        assert_eq!(*delays.last().unwrap(), RETRY_MAX);
        // Un seul nouvel essai programmé à la fois.
        assert!(sources.refuse(generation, &urls).retry_in.is_some());
    }

    #[test]
    fn un_second_refus_pendant_l_attente_ne_programme_rien_de_plus() {
        let mut sources = ArtSources::default();
        let (generation, urls) = asked(&mut sources);
        assert!(sources.refuse(generation, &urls).retry_in.is_some());
        assert_eq!(sources.resolve("/api/music/artwork/b"), (None, true));
        let (generation, urls) = sources.take_batch().expect("le lot de b, avec a");
        assert_eq!(urls.len(), 2);
        assert_eq!(sources.refuse(generation, &urls).retry_in, None);
    }

    #[test]
    fn l_oubli_vide_tout() {
        let mut sources = ArtSources::default();
        let (generation, urls) = asked(&mut sources);
        sources.accept(generation, &urls, vec![SHOWN.to_owned()]);
        sources.forget();
        assert_eq!(sources.resolve(ART), (None, true));
    }

    #[test]
    fn affichable() {
        assert!(displayable(SHOWN));
        assert!(displayable("file:///tmp/a.jpg"));
        assert!(displayable("data:image/png;base64,AA"));
        assert!(!displayable(ART));
        assert!(!displayable(""));
    }
}
