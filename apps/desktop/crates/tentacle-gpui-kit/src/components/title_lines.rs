//! LES LIGNES d'un titre, coupées ici et pas par GPUI : la sienne range l'espace d'une coupe en tête de la ligne
//! suivante quand la place est juste (« Montage /  (2024) » décalé), et coupe un titre trop long sans « … ».
//! PUR : la mesure est donnée.

/// Les mots d'un titre et leur largeur à une taille.
pub(super) struct Words<'a> {
    pub words: Vec<(&'a str, f32)>,
    pub space: f32,
}

impl Words<'_> {
    pub fn longest(&self) -> f32 {
        self.words.iter().map(|(_, width)| *width).fold(0.0, f32::max)
    }

    pub fn whole(&self) -> f32 {
        let gaps = self.words.len().saturating_sub(1) as f32;
        self.words.iter().map(|(_, width)| *width).sum::<f32>() + gaps * self.space
    }

    /// Combien de mots par ligne, dans cette place : autant qu'il en tient. Et la plus longue ligne.
    pub fn rows(&self, room: f32) -> (Vec<usize>, f32) {
        let (mut rows, mut line, mut longest) = (Vec::new(), 0.0f32, 0.0f32);
        for (_, width) in &self.words {
            match rows.last_mut() {
                Some(count) if line + self.space + width <= room => {
                    *count += 1;
                    line += self.space + width;
                }
                _ => {
                    rows.push(1);
                    line = *width;
                }
            }
            longest = longest.max(line);
        }
        (rows, longest)
    }

    /// Le plus petit espace où le titre garde ce nombre de lignes : elles s'équilibrent.
    pub fn balanced(&self, room: f32, count: usize) -> f32 {
        let mut low = self.longest().max(self.whole() / count.max(1) as f32).min(room);
        let mut high = room;
        while high - low > 2.0 {
            let middle = (low + high) / 2.0;
            if self.rows(middle).0.len() <= count {
                high = middle;
            } else {
                low = middle;
            }
        }
        high
    }

    /// Le titre, ligne à ligne : `lines` au plus, la dernière finit alors par « … », comme un mot plus long que la
    /// place.
    pub fn text(&self, rows: &[usize], lines: usize, room: f32, measure: impl Fn(&str) -> f32) -> String {
        let mut out: Vec<String> = Vec::new();
        let mut at = 0;
        for count in rows.iter().take(lines) {
            let words: Vec<&str> = self.words[at..at + count].iter().map(|(word, _)| *word).collect();
            let line = words.join(" ");
            let fits = measure(&line) <= room;
            out.push(if fits { line } else { ended(&line, room, &measure) });
            at += count;
        }
        if rows.len() > lines
            && let Some(last) = out.last_mut()
        {
            *last = ended(last, room, &measure);
        }
        out.join("\n")
    }
}

/// Une ligne qui n'est pas la fin : « … » au bout, et ce qu'il faut de lettres en moins.
fn ended(line: &str, room: f32, measure: impl Fn(&str) -> f32) -> String {
    let mut kept = line.to_owned();
    loop {
        let bare = kept.trim_end_matches(|c: char| c.is_whitespace() || ",;:-–—".contains(c));
        let shown = format!("{bare}…");
        if bare.is_empty() || measure(&shown) <= room {
            return shown;
        }
        kept.truncate(bare.len());
        kept.pop();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Dix points par lettre.
    fn measure(text: &str) -> f32 {
        text.chars().count() as f32 * 10.0
    }

    fn words(text: &str) -> Words<'_> {
        Words {
            words: text.split(' ').map(|word| (word, measure(word))).collect(),
            space: 10.0,
        }
    }

    #[test]
    fn no_line_starts_with_the_space_it_was_cut_at() {
        let title = words("Le Grand Montage (2024)");
        let (rows, longest) = title.rows(80.0);
        assert_eq!((rows.clone(), longest), (vec![2, 1, 1], 80.0));
        assert_eq!(title.text(&rows, 3, 80.0, measure), "Le Grand\nMontage\n(2024)");
    }

    #[test]
    fn a_title_too_long_ends_with_an_ellipsis_that_fits() {
        let title = words("Docteur Folamour ou comment apprendre");
        let (rows, _) = title.rows(200.0);
        assert_eq!(title.text(&rows, 1, 200.0, measure), "Docteur Folamour ou…");
        assert_eq!(
            title.text(&rows, 9, 200.0, measure),
            "Docteur Folamour ou\ncomment apprendre"
        );
        let word = words("Anticonstitutionnellement");
        assert_eq!(word.text(&[1], 1, 60.0, measure), "Antic…");
        assert_eq!(ended("Vingt mille,", 130.0, measure), "Vingt mille…");
    }

    #[test]
    fn its_lines_are_balanced_never_one_word_alone() {
        let title = words("Le seigneur des anneaux");
        assert_eq!(title.rows(190.0).0, vec![3, 1]);
        let width = title.balanced(190.0, 2);
        assert_eq!(title.rows(width).0, vec![2, 2]);
    }
}
