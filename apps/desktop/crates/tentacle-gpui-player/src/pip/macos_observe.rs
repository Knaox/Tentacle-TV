//! Ce que la fenêtre PiP de macOS dit de sa taille, par les avis d'AppKit : elle a changé de
//! taille (une image d'animation, la main sur un bord : la sortie de mpv suit) ; la main a LÂCHÉ
//! un bord (`NSWindowDidEndLiveResizeNotification` : la largeur choisie est retenue, la fenêtre
//! reposée au ratio exact). Les observateurs partent avec la fenêtre.

use std::ptr::NonNull;

use block2::RcBlock;
use objc2::rc::Retained;
use objc2::runtime::ProtocolObject;
use objc2_app_kit::{NSPanel, NSView};
use objc2_foundation::{NSNotification, NSNotificationCenter, NSObjectProtocol, NSSize, NSString};

type Observer = Retained<ProtocolObject<dyn NSObjectProtocol>>;

pub(super) struct SizeWatch(Vec<Observer>);

fn observe(center: &NSNotificationCenter, name: &str, panel: &NSPanel, act: impl Fn() + 'static) -> Observer {
    let block = RcBlock::new(move |_n: NonNull<NSNotification>| act());
    let name = NSString::from_str(name);
    let object = Some(panel as &objc2::runtime::AnyObject);
    // SAFETY : fil principal ; l'observateur est retiré avant la fenêtre (`Drop`).
    unsafe { center.addObserverForName_object_queue_usingBlock(Some(&name), object, None, &block) }
}

impl SizeWatch {
    /// `on_resize` : la nouvelle taille de la vue qui porte la vidéo ; `on_resize_end` : un bord
    /// tiré par la main est lâché.
    pub(super) fn start(
        panel: &NSPanel,
        host: Retained<NSView>,
        on_resize: Box<dyn Fn(NSSize)>,
        on_resize_end: Box<dyn Fn()>,
    ) -> Self {
        let center = NSNotificationCenter::defaultCenter();
        Self(vec![
            observe(&center, "NSWindowDidResizeNotification", panel, move || {
                on_resize(host.bounds().size)
            }),
            observe(&center, "NSWindowDidEndLiveResizeNotification", panel, move || {
                on_resize_end()
            }),
        ])
    }
}

impl Drop for SizeWatch {
    fn drop(&mut self) {
        let center = NSNotificationCenter::defaultCenter();
        for observer in self.0.drain(..) {
            let any: &objc2::runtime::AnyObject = (*observer).as_ref();
            // SAFETY : l'observateur rendu par `addObserverForName…`, retiré une fois.
            unsafe { center.removeObserver(any) };
        }
    }
}
