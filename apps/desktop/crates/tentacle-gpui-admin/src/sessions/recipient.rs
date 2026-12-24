//! Le DESTINATAIRE d'un message de l'administration.

/// À qui l'on écrit.
#[derive(Clone)]
pub enum Recipient {
    /// Une session : son identifiant, le nom du compte, « Application · Appareil ».
    Session { id: String, name: String, where_: String },
    /// Une salle : son identifiant, ses membres, et si le message entre dans son chat.
    Group {
        id: String,
        names: Vec<String>,
        to_chat: bool,
    },
}

impl Recipient {
    pub fn id(&self) -> &str {
        match self {
            Self::Session { id, .. } | Self::Group { id, .. } => id,
        }
    }
}
