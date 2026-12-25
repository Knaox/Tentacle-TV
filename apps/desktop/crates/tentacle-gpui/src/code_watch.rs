//! QUAND rendre le code qui ne sert plus (`code_pages.rs`), en dehors des rendez-vous du fil de purge (`allocator.rs`).
//! Une règle pure, sans horloge ni mesure à elle : essayée ici.

/// Quand rendre le code hors des rendez-vous : il a REGROSSI depuis le dernier rendu.
///
/// Un rendu retire tout le code du processus ; celui qui sert revient dans la minute qui suit
/// (mesuré à l'accueil : 28 Mo de fichiers résidents juste après, 58 quarante secondes plus tard —
/// le noyau remappe seize pages autour de chaque faute) : c'est le PLANCHER, relevé `REST`
/// passages après le rendu. Ensuite, une page visitée ou un défilement en rappellent davantage,
/// qui ne resservira pas (75 Mo après quatre pages) : au-delà de `GROWTH` au-dessus du plancher,
/// on rend de nouveau — et le plancher se relève une minute plus tard.
/// Au repos rien ne dépasse le plancher : rien n'est rendu, aucune faute de page pour rien.
///
/// Et une fois, quand l'app REDEVIENT CALME après un geste (25/12) : un défilement de plus d'une minute relevait le
/// plancher à son propre niveau, et ses 25 Mo de code restaient jusqu'au rendez-vous suivant, cinq minutes plus tard.
#[derive(Default)]
pub struct CodeWatch {
    /// Les pages de fichiers résidentes `REST` passages après le dernier rendu (`None` avant).
    floor: Option<usize>,
    /// Les passages depuis le dernier rendu (0 : il vient d'avoir lieu).
    since: u32,
    released: bool,
    /// Les images dessinées depuis le dernier rendu, et les passages de suite sans presque rien dessiner.
    drawn: u64,
    calm: u32,
}

impl CodeWatch {
    /// Ce qui est revenu au-dessus du plancher et vaut un rendu (16 Mio).
    const GROWTH: usize = 16 << 20;
    /// Les passages entre un rendu et le relevé du plancher (une minute) : jamais deux rendus
    /// dans la minute — le code qui revient coûte ses fautes de page (mineures).
    const REST: u32 = 15;
    /// Il y a eu un geste : une demi-seconde d'images à la cadence d'un écran rapide.
    const GESTURE: u64 = 120;
    /// Au calme : un curseur qui clignote, pas plus, deux passages de suite (huit secondes).
    const STILL: u64 = 12;
    const CALM: u32 = 2;
    /// En dessous, il n'y a que le code qui sert.
    const WORTH: usize = 64 << 20;

    /// Un passage du fil de purge : faut-il rendre le code ? `asked` : un rendez-vous (lancement,
    /// cinq minutes, fin d'un cœur de mpv). `resident` : les pages de fichiers du processus, en
    /// octets (`None` : pas de mesure sur ce système — seuls les rendez-vous comptent). `frames` : ce que l'interface a
    /// dessiné depuis le passage d'avant.
    pub fn pass(&mut self, asked: bool, resident: Option<usize>, frames: u64) -> bool {
        if frames <= Self::STILL {
            self.calm += 1;
        } else {
            (self.calm, self.drawn) = (0, self.drawn + frames);
        }
        if self.released {
            self.since = self.since.saturating_add(1);
            if self.since == Self::REST {
                self.floor = resident;
            }
        }
        let grown = matches!((self.floor, resident), (Some(floor), Some(now)) if now >= floor + Self::GROWTH);
        let settled = self.released
            && self.drawn >= Self::GESTURE
            && self.calm >= Self::CALM
            && resident.is_some_and(|now| now >= Self::WORTH);
        if asked || grown || settled {
            self.released = true;
            self.drawn = 0;
            self.since = 0;
            self.floor = None;
            return true;
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::CodeWatch;

    const MB: usize = 1 << 20;

    /// Un rendu demandé, puis la minute où le code qui sert revient : le plancher est posé.
    fn settled(floor_mb: usize) -> CodeWatch {
        let mut watch = CodeWatch::default();
        assert!(watch.pass(true, Some(140 * MB), 0));
        for pass in 1..=CodeWatch::REST {
            let back = floor_mb.min(28 + 2 * pass as usize);
            assert!(!watch.pass(false, Some(back * MB), 0), "passage {pass}");
        }
        watch
    }

    #[test]
    fn nothing_is_released_before_the_first_appointment() {
        let mut watch = CodeWatch::default();
        assert!(!watch.pass(false, Some(200 * MB), 0));
        assert!(!watch.pass(false, Some(400 * MB), 0));
        assert!(watch.pass(true, Some(400 * MB), 0));
    }

    #[test]
    fn the_code_that_serves_comes_back_without_a_new_release() {
        // 28 Mo juste après le rendu, 58 une minute plus tard : c'est le plancher, pas une hausse.
        let mut watch = settled(58);
        for _ in 0..200 {
            assert!(!watch.pass(false, Some(60 * MB), 0));
        }
    }

    #[test]
    fn code_called_back_by_a_visit_is_released_again() {
        let mut watch = settled(58);
        // Quatre pages visitées : 75 Mo — rendu au passage même.
        assert!(!watch.pass(false, Some(70 * MB), 0));
        assert!(watch.pass(false, Some(75 * MB), 0));
        // Puis plus rien dans la minute, même si le code revient plus haut…
        for _ in 1..CodeWatch::REST {
            assert!(!watch.pass(false, Some(90 * MB), 0));
        }
        // … où le plancher se relève (90 Mo : on navigue encore), sans rendu.
        assert!(!watch.pass(false, Some(90 * MB), 0));
        assert!(!watch.pass(false, Some(95 * MB), 0));
        assert!(watch.pass(false, Some(106 * MB), 0));
    }

    #[test]
    fn without_a_measure_only_appointments_count() {
        let mut watch = CodeWatch::default();
        assert!(watch.pass(true, None, 0));
        for _ in 0..40 {
            assert!(!watch.pass(false, None, 0));
        }
        assert!(watch.pass(true, None, 0));
    }

    #[test]
    fn the_code_of_a_gesture_goes_when_the_app_is_calm_again() {
        let mut watch = settled(58);
        // Deux minutes de défilement : le plancher a suivi, rien ne se rend sous la main.
        for _ in 0..30 {
            assert!(!watch.pass(false, Some(72 * MB), 960));
        }
        assert!(!watch.pass(false, Some(72 * MB), 3), "la main vient de s'arrêter");
        assert!(watch.pass(false, Some(72 * MB), 3));
        // Le code qui sert revient ; sans nouveau geste, plus rien ne part.
        for _ in 0..40 {
            assert!(!watch.pass(false, Some(66 * MB), 8));
        }
        // Un geste qui n'a presque rien rappelé ne vaut pas un rendu.
        assert!(!watch.pass(false, Some(60 * MB), 400));
        assert!(!watch.pass(false, Some(60 * MB), 0) && !watch.pass(false, Some(60 * MB), 0));
    }
}
