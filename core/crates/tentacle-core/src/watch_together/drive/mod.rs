//! Le moteur de synchronisation PAR LA PORTE — le « siège » d'un appareil
//! dans une séance.
//!
//! Le moteur (`engine`) vit dans le cœur : son état est gardé d'une intention
//! à la suivante (`seat::WtDrive`, une case du contexte), ses échéances sont
//! tenues par la minuterie du socle (`context.timers`) et non plus par le
//! client. Le client garde ce qui ne peut pas le quitter : son LECTEUR, dont
//! il pousse des instantanés (`snapshot`), et — tant que le canal de séance
//! n'est pas dans le cœur — sa socket, dont il relaie les messages.
//!
//!   client → cœur : rendu (séance, titre), instantanés et évènements du
//!                   lecteur, messages et état du canal, échantillons d'horloge ;
//!   cœur → client : ordres au lecteur, messages à envoyer, demandes d'horloge
//!                   (`WatchTogetherEvent`).

#[cfg(test)]
mod bench;
pub mod door;
mod outgoing;
pub mod seat;
pub mod snapshot;
#[cfg(test)]
mod snapshot_tests;
#[cfg(test)]
mod tests;
