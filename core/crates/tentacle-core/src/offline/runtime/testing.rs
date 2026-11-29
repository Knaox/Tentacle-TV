//! Les essais du moteur PAR LA PORTE : un disque en mémoire à la place du
//! vrai (rien ne s'écrit sur la machine), que le test tient par l'autre bout
//! — c'est lui qui joue le pilote natif.

use std::rc::Rc;

use crate::context::CoreContext;
use crate::offline::engine::testing::MemoryFiles;
use crate::offline::state::OfflineState;

/// Pose un disque en mémoire pour le prochain `engineOpen` de ce cœur, et le
/// rend. La base, elle, s'ouvre en mémoire par `dbPath: ":memory:"`.
pub fn use_memory_files(context: &CoreContext) -> Rc<MemoryFiles> {
    let files = Rc::new(MemoryFiles::default());
    context.with_state(|state: &mut OfflineState| state.memory_files = Some(files.clone()));
    files
}
