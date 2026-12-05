//! macOS : une ASSERTION d'alimentation d'IOKit, celle que prennent les lecteurs vidéo —
//! `PreventUserIdleDisplaySleep` tient l'écran (et le système avec lui),
//! `PreventUserIdleSystemSleep` le système seul. Elle se voit dans `pmset -g assertions`, au nom
//! de l'app ; le système la reprend de lui-même si le processus meurt. Permise dans le bac à sable
//! du Mac App Store (API publique d'IOKit, sans droit particulier).

use objc2_core_foundation::CFString;
use tentacle_core::playback::keep_awake::Hold;

use super::REASON;

/// `IOPMAssertionID`, `IOPMAssertionLevel`, `IOReturn` (`IOKit/pwr_mgt/IOPMLib.h`).
type AssertionId = u32;
const LEVEL_ON: u32 = 255;
const SUCCESS: i32 = 0;

#[link(name = "IOKit", kind = "framework")]
unsafe extern "C" {
    fn IOPMAssertionCreateWithName(kind: &CFString, level: u32, name: &CFString, id: *mut AssertionId) -> i32;
    fn IOPMAssertionRelease(id: AssertionId) -> i32;
}

#[derive(Default)]
pub struct Keeper {
    held: Option<AssertionId>,
}

impl Keeper {
    pub fn apply(&mut self, hold: Hold) {
        if let Some(id) = self.held.take() {
            // SAFETY : un identifiant rendu par `IOPMAssertionCreateWithName`, relâché une seule fois.
            unsafe { IOPMAssertionRelease(id) };
        }
        let kind = match hold {
            Hold::Nothing => return,
            Hold::System => "PreventUserIdleSystemSleep",
            Hold::Display => "PreventUserIdleDisplaySleep",
        };
        let (kind, name) = (CFString::from_str(kind), CFString::from_str(REASON));
        let mut id: AssertionId = 0;
        // SAFETY : deux chaînes vivantes le temps de l'appel, un identifiant à écrire.
        let result = unsafe { IOPMAssertionCreateWithName(&kind, LEVEL_ON, &name, &mut id) };
        if result == SUCCESS {
            self.held = Some(id);
        } else {
            eprintln!("[veille] assertion d'alimentation refusée ({result:#x})");
        }
    }
}

impl Drop for Keeper {
    fn drop(&mut self) {
        self.apply(Hold::Nothing);
    }
}
