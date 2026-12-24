//! Le NOM d'un groupe porteur d'invitation — ce qu'un compte peut dire à un
//! autre par SyncPlay, avec le jeton de l'utilisateur.
//!
//! Jellyfin ne laisse passer AUCUN message ciblé d'un compte simple à un autre
//! (les sessions des autres ne se listent pas ; relevé du 24/11 sur 10.11.11).
//! La seule chose qu'un compte voit des autres, c'est la LISTE des groupes
//! SyncPlay : leur nom, leur état, les noms de leurs participants. Le nom d'un
//! groupe est donc le message — fixé à sa création, lisible par tous :
//!
//!   `Invitation → Alice, Bob | Groupe de Chloé | tentacle:1:<groupe>`
//!
//! - les invités, par leur NOM de compte (SyncPlay ne nomme ses participants
//!   que par leur nom ; Jellyfin les tient uniques sans égard à la casse, et
//!   n'y admet ni virgule ni barre) ;
//! - le nom du groupe où l'on est invité (pour qui lit la liste dans un autre
//!   client de Jellyfin : la phrase se comprend) ;
//! - l'identifiant de ce groupe.
//!
//! - le titre qui ATTEND dans ce groupe, s'il y en a un (24/12), entre les deux :
//!   `… | Groupe de Chloé | titre:<titre> | tentacle:1:<groupe>`. Une app d'avant le lit comme la fin du nom
//!   du groupe, qu'elle ne montre nulle part : elle reste invitée.
//!
//! Aucune HEURE n'y est écrite (deux appareils n'ont pas la même) : une
//! invitation vaut tant que son groupe porteur existe ET que l'inviteur est
//! encore dans le groupe visé (`inbox`) — c'est l'inviteur qui la retire.
//!
//! Module PUR : ni horloge ni réseau.

/// Le marqueur de la forme, et sa version (une forme nouvelle prendra `2`).
const MARK: &str = "tentacle:1:";
const TITLE: &str = "titre:";
const HEAD: &str = "Invitation → ";
const PART: &str = " | ";
const NAMES: &str = ", ";

/// Ce que dit le nom d'un groupe porteur.
#[derive(Clone, Debug, PartialEq)]
pub struct Invitation {
    /// Les comptes invités, par leur nom.
    pub invitees: Vec<String>,
    /// Le nom du groupe où l'on est invité.
    pub group_name: String,
    /// Son identifiant (32 chiffres hexadécimaux, sans tiret).
    pub group_id: String,
    /// Le titre qui attend dans ce groupe.
    pub item_id: Option<String>,
}

/// La longueur d'un identifiant de Jellyfin, sans tiret.
const ID_LEN: usize = 32;

/// L'identifiant d'un groupe, réduit à ses chiffres (Jellyfin l'écrit avec ou sans tirets).
pub fn bare_id(id: &str) -> String {
    id.chars()
        .filter(char::is_ascii_hexdigit)
        .map(|c| c.to_ascii_lowercase())
        .collect()
}

/// Ce qu'un nom ne peut pas porter sans casser la forme (un nom de groupe est libre, lui).
fn plain(text: &str) -> String {
    text.replace('|', "/").trim().to_owned()
}

impl Invitation {
    /// Le nom à donner au groupe porteur.
    pub fn write(&self) -> String {
        let invitees: Vec<String> = self.invitees.iter().map(|name| plain(name)).collect();
        let title = self.item_id.as_deref().map(bare_id).filter(|id| id.len() == ID_LEN);
        format!(
            "{HEAD}{}{PART}{}{}{PART}{MARK}{}",
            invitees.join(NAMES),
            plain(&self.group_name),
            title.map(|id| format!("{PART}{TITLE}{id}")).unwrap_or_default(),
            bare_id(&self.group_id)
        )
    }

    /// Lit le nom d'un groupe ; rien s'il n'est pas un porteur (ou d'une forme
    /// plus récente) : jamais une erreur, jamais une invitation devinée.
    pub fn parse(name: &str) -> Option<Self> {
        let (rest, tail) = name.rsplit_once(PART)?;
        let group_id = tail.strip_prefix(MARK)?;
        let (head, group) = rest.split_once(PART)?;
        let titled = group
            .rsplit_once(PART)
            .and_then(|(group, title)| Some((group, title.strip_prefix(TITLE)?)))
            .filter(|(_, id)| id.len() == ID_LEN && bare_id(id) == *id);
        let (group_name, item_id) = titled.map_or((group, None), |(group, id)| (group, Some(id.to_owned())));
        let invitees: Vec<String> = head
            .strip_prefix(HEAD)?
            .split(NAMES)
            .map(|name| name.trim().to_owned())
            .filter(|name| !name.is_empty())
            .collect();
        // L'identifiant tel qu'écrit : 32 chiffres hexadécimaux, rien d'autre (une forme plus récente s'écarte).
        if invitees.is_empty() || group_id.len() != ID_LEN || bare_id(group_id) != group_id {
            return None;
        }
        Some(Self {
            invitees,
            group_name: group_name.trim().to_owned(),
            group_id: group_id.to_owned(),
            item_id,
        })
    }

    /// Ce compte est-il invité ? (sans égard à la casse, comme Jellyfin)
    pub fn names(&self, account: &str) -> bool {
        let account = account.trim().to_lowercase();
        !account.is_empty() && self.invitees.iter().any(|name| name.to_lowercase() == account)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const GROUP: &str = "0d3c1b5400004000800000000000a1b2";

    fn invitation(invitees: &[&str]) -> Invitation {
        Invitation {
            invitees: invitees.iter().map(|name| (*name).to_owned()).collect(),
            group_name: "Groupe de Chloé".to_owned(),
            group_id: GROUP.to_owned(),
            item_id: None,
        }
    }

    #[test]
    fn the_waiting_title_travels_and_an_app_of_before_still_reads_the_invitation() {
        const FILM: &str = "00000000000000000000000000000808";
        let titled = Invitation {
            item_id: Some(FILM.to_owned()),
            ..invitation(&["Alice"])
        };
        let written = titled.write();
        assert_eq!(
            written,
            format!("Invitation → Alice | Groupe de Chloé | titre:{FILM} | tentacle:1:{GROUP}")
        );
        assert_eq!(Invitation::parse(&written), Some(titled));
        // La lecture d'avant : l'identifiant en queue, les invités en tête.
        let (rest, tail) = written.rsplit_once(PART).unwrap();
        assert_eq!(tail.strip_prefix(MARK), Some(GROUP));
        assert_eq!(rest.split_once(PART).unwrap().0, "Invitation → Alice");
        // Un groupe qui s'appelle vraiment ainsi, ou un titre illisible : pas de titre.
        for name in ["titre:court", "titre:"] {
            let read =
                Invitation::parse(&format!("Invitation → Alice | Groupe | {name} | tentacle:1:{GROUP}")).unwrap();
            assert_eq!(read.item_id, None, "{name}");
        }
    }

    #[test]
    fn a_written_name_reads_back_the_same() {
        let written = invitation(&["Alice", "Bob le Grand"]).write();
        assert_eq!(
            written,
            format!("Invitation → Alice, Bob le Grand | Groupe de Chloé | tentacle:1:{GROUP}")
        );
        assert_eq!(
            Invitation::parse(&written),
            Some(invitation(&["Alice", "Bob le Grand"]))
        );
        // L'identifiant de Jellyfin, avec tirets et capitales, se lit pareil.
        let dashed = Invitation {
            group_id: "0D3C1B54-0000-4000-8000-00000000A1B2".to_owned(),
            ..invitation(&["Alice"])
        };
        assert_eq!(Invitation::parse(&dashed.write()).unwrap().group_id, GROUP);
    }

    #[test]
    fn an_ordinary_group_name_is_never_an_invitation() {
        for name in [
            "",
            "Groupe de Chloé",
            "Invitation → Alice | Groupe de Chloé",
            "Invitation → Alice | Groupe | tentacle:1:court",
            &format!("Invitation → Alice | Groupe | tentacle:2:{GROUP}"),
            &format!("Invitation → Alice | Groupe | tentacle:1:{GROUP}:1795512600"),
            &format!("Invitation →  | Groupe | tentacle:1:{GROUP}"),
            &format!("Soirée | Groupe | tentacle:1:{GROUP}"),
        ] {
            assert_eq!(Invitation::parse(name), None, "{name}");
        }
    }

    #[test]
    fn a_group_name_with_a_bar_does_not_break_the_form() {
        let odd = Invitation {
            group_name: "Films | séries".to_owned(),
            ..invitation(&["Alice"])
        };
        let read = Invitation::parse(&odd.write()).unwrap();
        assert_eq!(read.group_name, "Films / séries");
        assert_eq!(read.invitees, ["Alice"]);
    }

    #[test]
    fn an_account_is_named_whatever_its_case() {
        let invitation = invitation(&["Alice", "Bob"]);
        assert!(invitation.names("alice"));
        assert!(invitation.names(" BOB "));
        assert!(!invitation.names("Chloé"));
        assert!(!invitation.names(""));
    }
}
