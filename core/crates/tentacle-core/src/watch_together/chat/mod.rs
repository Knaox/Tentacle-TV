//! Le CHAT de groupe tenu par le cœur (séance avec serveur : SyncPlay n'en a
//! pas) — l'état (`state`, réducteur porté de `chatState.ts`), le canal
//! (`runtime` : lecture, débit, « je tape »), la vue (`view`), la recherche de GIF (`gifs`) ;
//! et l'appui sur sa bulle (`press` : clic ou glisser).

pub mod gifs;
pub mod outbox;
pub mod press;
pub mod runtime;
pub mod state;
#[cfg(test)]
mod tests;
pub mod thread;
pub mod view;
