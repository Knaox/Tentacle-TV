//! Le TITRE de la vue d'ensemble : l'état du serveur en deux mots (« Tout va bien. », « 1 point à régler. »),
//! puis la phrase qui dit ce qui se passe et ce qui attend.
use tentacle_client::AdminAttention;
use tentacle_gpui_kit::t;

/// Ce qui se lit en ce moment.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Watching {
    pub playing: u32,
    pub paused: u32,
    pub groups: u32,
}

/// L'état, avant ses mots. PUR.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verdict {
    Checking,
    Blocking(usize),
    Unknown,
    Good,
}

pub fn verdict(settled: bool, blocking: usize, services_failed: bool) -> Verdict {
    match (settled, blocking) {
        (false, _) => Verdict::Checking,
        (true, 1..) => Verdict::Blocking(blocking),
        (true, 0) if services_failed => Verdict::Unknown,
        (true, 0) => Verdict::Good,
    }
}

pub fn title(verdict: Verdict) -> String {
    match verdict {
        Verdict::Checking => t!("mueAdmin:overview.titleChecking"),
        Verdict::Blocking(count) => t!("mueAdmin:overview.titleBlocking", count = count),
        Verdict::Unknown => t!("mueAdmin:overview.titleUnknown"),
        Verdict::Good => t!("mueAdmin:overview.titleGood"),
    }
}

/// « 3 personnes regardent quelque chose, dont 1 en pause. 1 recommandation vous attend. »
pub fn sentence(attention: &AdminAttention, verdict: Verdict, watching: Option<Watching>) -> String {
    let mut said = Vec::new();
    if verdict == Verdict::Unknown {
        said.push(t!("mueAdmin:overview.unknownHint"));
    }
    if let Some(now) = watching {
        said.push(match (now.playing, now.paused) {
            (0, _) => t!("mueAdmin:overview.nobody"),
            (playing, 0) => t!("mueAdmin:overview.watching", count = playing),
            (playing, paused) => format!(
                "{} {}",
                t!("mueAdmin:overview.watching", count = playing),
                t!("mueAdmin:overview.paused", count = paused)
            ),
        });
        if now.groups > 0 {
            said.push(t!("mueAdmin:overview.groups", count = now.groups));
        }
    }
    let waiting = attention.recommendations.len();
    if waiting > 0 {
        said.push(t!("mueAdmin:overview.recommendations", count = waiting));
    }
    said.join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn un_point_a_regler_passe_avant_un_etat_illisible() {
        assert_eq!(verdict(false, 2, false), Verdict::Checking);
        assert_eq!(verdict(true, 2, true), Verdict::Blocking(2));
        assert_eq!(verdict(true, 0, true), Verdict::Unknown);
        assert_eq!(verdict(true, 0, false), Verdict::Good);
    }
}
