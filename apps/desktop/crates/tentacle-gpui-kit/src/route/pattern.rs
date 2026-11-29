//! Les motifs de route — ceux du web (`apps/web/src/App.tsx`), à la lettre : segments fixes,
//! `:nom` (un segment), `*` (le reste). PUR, testé.
use std::collections::HashMap;

/// Ce qu'un motif a lu dans un chemin : `:id` → sa valeur.
pub type Params = HashMap<String, String>;

#[derive(Clone, Debug, PartialEq, Eq)]
enum Segment {
    Fixed(String),
    Param(String),
    Rest,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pattern {
    segments: Vec<Segment>,
}

fn split(path: &str) -> impl Iterator<Item = &str> {
    path.split('/').filter(|part| !part.is_empty())
}

impl Pattern {
    pub fn parse(pattern: &str) -> Self {
        let segments = split(pattern)
            .map(|part| match part.strip_prefix(':') {
                Some(name) => Segment::Param(name.to_owned()),
                None if part == "*" => Segment::Rest,
                None => Segment::Fixed(part.to_owned()),
            })
            .collect();
        Self { segments }
    }

    /// Les paramètres si le chemin répond au motif.
    pub fn matches(&self, path: &str) -> Option<Params> {
        let mut params = Params::new();
        let mut parts = split(path);
        for segment in &self.segments {
            match segment {
                Segment::Rest => {
                    params.insert("*".to_owned(), parts.by_ref().collect::<Vec<_>>().join("/"));
                    return Some(params);
                }
                Segment::Fixed(expected) => {
                    if parts.next()? != expected {
                        return None;
                    }
                }
                Segment::Param(name) => {
                    params.insert(name.clone(), parts.next()?.to_owned());
                }
            }
        }
        parts.next().is_none().then_some(params)
    }

    /// Le plus précis l'emporte (comme le routeur du web) : plus de segments fixes, puis moins de
    /// paramètres ; un motif à `*` passe en dernier.
    pub fn rank(&self) -> (bool, usize, usize) {
        let fixed = self.segments.iter().filter(|s| matches!(s, Segment::Fixed(_))).count();
        let rest = self.segments.iter().any(|s| matches!(s, Segment::Rest));
        (!rest, fixed, usize::MAX - self.segments.len())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_fixed_route_a_parameter_and_the_rest() {
        assert!(Pattern::parse("/").matches("/").is_some());
        assert!(Pattern::parse("/settings").matches("/settings/").is_some());
        let params = Pattern::parse("/library/:libraryId")
            .matches("/library/abc")
            .expect("répond");
        assert_eq!(params["libraryId"], "abc");
        assert!(Pattern::parse("/library/:libraryId").matches("/library").is_none());
        assert!(
            Pattern::parse("/library/:libraryId")
                .matches("/library/abc/x")
                .is_none()
        );
        let rest = Pattern::parse("/admin/*").matches("/admin/users/42").expect("répond");
        assert_eq!(rest["*"], "users/42");
    }

    #[test]
    fn the_most_specific_pattern_wins() {
        let mut patterns = [
            Pattern::parse("/settings/*"),
            Pattern::parse("/settings/:tab"),
            Pattern::parse("/settings/playback"),
        ];
        patterns.sort_by_key(|pattern| std::cmp::Reverse(pattern.rank()));
        assert_eq!(patterns[0], Pattern::parse("/settings/playback"));
        assert_eq!(patterns[2], Pattern::parse("/settings/*"));
    }
}
