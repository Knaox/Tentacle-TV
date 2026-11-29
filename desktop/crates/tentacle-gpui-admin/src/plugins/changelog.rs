//! Les notes de version d'un plugin (`changelog.ts`), telles que son registre les publie : du
//! Markdown sommaire, un bloc `### FR` et un bloc `### EN`. Lues en structures (titres, puces sur
//! deux niveaux, gras, code) — jamais rendues comme du balisage : le texte vient d'un registre,
//! parfois tiers. Un lien garde son texte et perd sa cible, pour la même raison.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Span {
    pub text: String,
    pub strong: bool,
    pub code: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Block {
    Heading(Vec<Span>),
    Item { depth: u8, spans: Vec<Span> },
    Paragraph(Vec<Span>),
}

/// `# …` à `###### …` : le texte du titre.
fn heading(line: &str) -> Option<&str> {
    let hashes = line.len() - line.trim_start_matches('#').len();
    let rest = &line[hashes..];
    ((1..=6).contains(&hashes) && rest.starts_with(char::is_whitespace)).then(|| rest.trim())
}

/// `- …`, `* …`, `+ …` (indentation gardée) : la profondeur et le texte.
fn bullet(line: &str) -> Option<(u8, &str)> {
    let body = line.trim_start();
    let indent = line.len() - body.len();
    let mut chars = body.chars();
    let mark = chars.next()?;
    let rest = chars.as_str();
    (matches!(mark, '-' | '*' | '+') && rest.starts_with(char::is_whitespace))
        .then(|| (u8::from(indent >= 2), rest.trim()))
}

/// Le bloc de la langue voulue (« fr », « en-US »…), l'anglais à défaut, le premier sinon ; le
/// texte entier s'il n'est pas découpé par langue.
pub fn changelog_for(text: &str, language: &str) -> String {
    let mut sections: Vec<(String, Vec<&str>)> = Vec::new();
    for line in text.lines() {
        let lang =
            heading(line.trim()).filter(|lang| lang.eq_ignore_ascii_case("fr") || lang.eq_ignore_ascii_case("en"));
        match lang {
            Some(lang) => sections.push((lang.to_ascii_lowercase(), Vec::new())),
            None => {
                if let Some((_, lines)) = sections.last_mut() {
                    lines.push(line);
                }
            }
        }
    }
    if sections.is_empty() {
        return text.trim().to_owned();
    }
    let wanted = language.get(..2).unwrap_or(language).to_ascii_lowercase();
    let find = |lang: &str| sections.iter().find(|(known, _)| known == lang);
    let chosen = find(&wanted).or_else(|| find("en")).unwrap_or(&sections[0]);
    chosen.1.join("\n").trim().to_owned()
}

/// `**gras**`, `` `code` `` et `[texte](lien)` → segments ; le reste tel quel.
pub fn parse_inline(text: &str) -> Vec<Span> {
    let plain = |text: &str| Span {
        text: text.to_owned(),
        strong: false,
        code: false,
    };
    let mut spans = Vec::new();
    let mut rest = text;
    let mut pending = String::new();
    while let Some(c) = rest.chars().next() {
        let matched = if let Some(after) = rest.strip_prefix("**") {
            after
                .find('*')
                .filter(|&end| end > 0 && after[end..].starts_with("**"))
                .map(|end| {
                    (
                        Span {
                            strong: true,
                            ..plain(&after[..end])
                        },
                        &after[end + 2..],
                    )
                })
        } else if let Some(after) = rest.strip_prefix('`') {
            after.find('`').filter(|&end| end > 0).map(|end| {
                (
                    Span {
                        code: true,
                        ..plain(&after[..end])
                    },
                    &after[end + 1..],
                )
            })
        } else if let Some(after) = rest.strip_prefix('[') {
            link(after).map(|(label, tail)| (plain(label), tail))
        } else {
            None
        };
        match matched {
            Some((span, tail)) => {
                if !pending.is_empty() {
                    spans.push(plain(&std::mem::take(&mut pending)));
                }
                spans.push(span);
                rest = tail;
            }
            None => {
                pending.push(c);
                rest = &rest[c.len_utf8()..];
            }
        }
    }
    if !pending.is_empty() {
        spans.push(plain(&pending));
    }
    spans
}

/// `texte](cible)` : le texte, et ce qui suit la cible — une paire de parenthèses dans la cible
/// (« alert(1) ») est consommée en entier.
fn link(after: &str) -> Option<(&str, &str)> {
    let close = after.find(']')?;
    let label = &after[..close];
    if label.is_empty() || label.contains('[') {
        return None;
    }
    let target = after[close + 1..].strip_prefix('(')?;
    let mut depth = 0;
    for (index, c) in target.char_indices() {
        match c {
            '(' if depth == 0 => depth = 1,
            '(' => return None,
            ')' if depth == 1 => depth = 0,
            ')' => return Some((label, &target[index + 1..])),
            _ => {}
        }
    }
    None
}

/// Les blocs à afficher ; une ligne sans puce qui suit une puce la prolonge.
pub fn parse_changelog(text: &str) -> Vec<Block> {
    let mut blocks = Vec::new();
    let mut open: Option<(bool, u8, String)> = None;
    let flush = |open: &mut Option<(bool, u8, String)>, blocks: &mut Vec<Block>| {
        if let Some((item, depth, raw)) = open.take() {
            let spans = parse_inline(&raw);
            blocks.push(if item {
                Block::Item { depth, spans }
            } else {
                Block::Paragraph(spans)
            });
        }
    };
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            flush(&mut open, &mut blocks);
        } else if let Some(title) = heading(trimmed) {
            flush(&mut open, &mut blocks);
            blocks.push(Block::Heading(parse_inline(title)));
        } else if let Some((depth, body)) = bullet(line) {
            flush(&mut open, &mut blocks);
            open = Some((true, depth, body.to_owned()));
        } else if let Some((_, _, raw)) = open.as_mut() {
            raw.push(' ');
            raw.push_str(trimmed);
        } else {
            open = Some((false, 0, trimmed.to_owned()));
        }
    }
    flush(&mut open, &mut blocks);
    blocks
}

#[cfg(test)]
mod tests {
    use super::*;

    fn texts(spans: &[Span]) -> Vec<(&str, bool, bool)> {
        spans
            .iter()
            .map(|span| (span.text.as_str(), span.strong, span.code))
            .collect()
    }

    #[test]
    fn the_admin_language_is_chosen_then_english_then_the_first() {
        let notes = "### FR\n- Nouveau\n### EN\n- New";
        assert_eq!(changelog_for(notes, "fr-FR"), "- Nouveau");
        assert_eq!(changelog_for(notes, "de"), "- New");
        assert_eq!(changelog_for("- Seul", "fr"), "- Seul");
        assert_eq!(changelog_for("## FR\nUn\n", "en"), "Un");
    }

    #[test]
    fn bold_code_and_links_become_spans_and_links_lose_their_target() {
        let spans = parse_inline("Voir **ceci**, `x` et [le site](https://a.test/alert(1)).");
        assert_eq!(
            texts(&spans),
            vec![
                ("Voir ", false, false),
                ("ceci", true, false),
                (", ", false, false),
                ("x", false, true),
                (" et ", false, false),
                ("le site", false, false),
                (".", false, false),
            ]
        );
        assert_eq!(texts(&parse_inline("a ** b")), vec![("a ** b", false, false)]);
    }

    #[test]
    fn bullets_nest_and_continue_and_headings_stand_alone() {
        let blocks = parse_changelog("## Ajouts\n- un\n  suite\n  - sous\n\nfin");
        assert_eq!(blocks.len(), 4);
        assert!(matches!(&blocks[0], Block::Heading(_)));
        assert!(matches!(&blocks[1], Block::Item { depth: 0, spans } if spans[0].text == "un suite"));
        assert!(matches!(&blocks[2], Block::Item { depth: 1, .. }));
        assert!(matches!(&blocks[3], Block::Paragraph(_)));
    }
}
