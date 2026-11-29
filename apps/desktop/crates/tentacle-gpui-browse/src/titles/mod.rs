//! LES TITRES HORS BIBLIOTHÈQUE — ce qu'une extension du serveur sait dire et faire d'un titre
//! que la bibliothèque n'a pas (son contrat `titles`) : la carte d'un tel titre
//! (`ExternalResultCard` du web), sa pastille d'état, le geste « Demander ».
//!
//! Le bureau ne connaît AUCUNE extension : il lit ce que le moteur rend du contrat déclaré
//! (`RemoteIntent`), dans les mots de l'extension. Sans extension qui le déclare, rien ici ne
//! se dessine.
pub mod ask;
pub mod badge;
pub mod card;
mod card_hover;
pub mod preview;
pub mod request;
pub mod saga_slot;
mod season_rows;
pub mod seasons;
pub mod store;
