//! Windows : LE PÉRIPHÉRIQUE DirectComposition de la couche vidéo, un pour le processus. Le créer prend le temps d'un
//! périphérique D3D11 (des dizaines de millisecondes, selon le pilote) : fait d'avance (`video/warm.rs`), gardé d'une
//! lecture à l'autre, refait si la carte graphique l'a perdu (pilote mis à jour, veille).

use std::sync::Mutex;

use windows::Win32::Foundation::HMODULE;
use windows::Win32::Graphics::Direct3D::D3D_DRIVER_TYPE_HARDWARE;
use windows::Win32::Graphics::Direct3D11::{
    D3D11_CREATE_DEVICE_BGRA_SUPPORT, D3D11_SDK_VERSION, D3D11CreateDevice, ID3D11Device,
};
use windows::Win32::Graphics::DirectComposition::{DCompositionCreateDevice, IDCompositionDevice};
use windows::Win32::Graphics::Dxgi::{IDXGIAdapter, IDXGIDevice};
use windows::core::Interface;

/// Ce qu'on tient : `None`, DirectComposition refusée par ce système (Wine) — elle le restera, et l'attente au clic ne se
/// paie pas une seconde fois.
struct Kept(Option<IDCompositionDevice>);

// SÛRETÉ : les objets de DirectComposition n'appartiennent à aucun fil ; celui-ci est créé d'avance sur un fil de travail,
// puis employé par le seul fil de l'interface. Le verrou sépare les deux.
unsafe impl Send for Kept {}

impl Kept {
    fn still_good(&self) -> bool {
        // SAFETY : une question à un objet COM vivant.
        self.0
            .as_ref()
            .is_none_or(|device| unsafe { device.CheckDeviceState() }.is_ok_and(|valid| valid.as_bool()))
    }

    /// Sur un périphérique D3D11 matériel, comme `dcomp_context_windows.cpp`. Celui-là refusé : rien n'est retenu, on
    /// redemandera.
    fn create() -> Option<Self> {
        let mut device: Option<ID3D11Device> = None;
        // SAFETY : appels COM documentés ; les sorties sont à nous.
        unsafe {
            D3D11CreateDevice(
                None::<&IDXGIAdapter>,
                D3D_DRIVER_TYPE_HARDWARE,
                HMODULE::default(),
                D3D11_CREATE_DEVICE_BGRA_SUPPORT,
                None,
                D3D11_SDK_VERSION,
                Some(&mut device),
                None,
                None,
            )
            .ok()?;
            let dxgi: IDXGIDevice = device?.cast().ok()?;
            Some(Self(DCompositionCreateDevice(&dxgi).ok()))
        }
    }
}

static KEPT: Mutex<Option<Kept>> = Mutex::new(None);

/// Le périphérique de la surface : celui qu'on tient, ou un neuf.
pub(super) fn composition_device() -> Option<IDCompositionDevice> {
    let mut kept = KEPT.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    if !kept.as_ref().is_some_and(Kept::still_good) {
        *kept = Kept::create();
    }
    kept.as_ref()?.0.clone()
}

/// D'avance, hors du fil de l'interface.
pub(crate) fn warm_device() {
    let _ = composition_device();
}
