//! Windows : l'ÉTAT D'EXÉCUTION du fil (`SetThreadExecutionState`) — `ES_CONTINUOUS` le fait durer
//! jusqu'à l'appel suivant, `ES_DISPLAY_REQUIRED` tient l'écran, `ES_SYSTEM_REQUIRED` le système.
//! L'état appartient au FIL qui l'a posé : `apply` n'est appelé que sur le fil de l'interface, qui
//! vit autant que l'app ; le système l'oublie à la mort du fil. Jamais éprouvé sur une vraie machine.

use tentacle_core::playback::keep_awake::Hold;

const ES_SYSTEM_REQUIRED: u32 = 0x0000_0001;
const ES_DISPLAY_REQUIRED: u32 = 0x0000_0002;
const ES_CONTINUOUS: u32 = 0x8000_0000;

#[link(name = "kernel32")]
unsafe extern "system" {
    fn SetThreadExecutionState(flags: u32) -> u32;
}

#[derive(Default)]
pub struct Keeper {
    /// Un état est posé sur le fil (rien à défaire sinon).
    held: bool,
}

impl Keeper {
    pub fn apply(&mut self, hold: Hold) {
        if hold == Hold::Nothing && !self.held {
            return;
        }
        self.held = hold != Hold::Nothing;
        let flags = match hold {
            Hold::Nothing => ES_CONTINUOUS,
            Hold::System => ES_CONTINUOUS | ES_SYSTEM_REQUIRED,
            Hold::Display => ES_CONTINUOUS | ES_SYSTEM_REQUIRED | ES_DISPLAY_REQUIRED,
        };
        // SAFETY : une fonction de kernel32 sans pointeur ; zéro dit un refus.
        if unsafe { SetThreadExecutionState(flags) } == 0 {
            eprintln!("[veille] SetThreadExecutionState refusé");
        }
    }
}
