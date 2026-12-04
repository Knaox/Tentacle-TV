//! Ce que la fenêtre PiP de macOS dit d'elle-même, par les avis d'AppKit : elle a changé de
//! taille (une image d'animation, un bord tiré : la sortie de mpv suit) ; elle a changé de place
//! (portée, emportée par la fenêtre de l'application, glissée : ses bords tirables peuvent
//! changer). Les observateurs partent avec la fenêtre.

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
    /// `on_resize` : la nouvelle taille de la vue qui porte la vidéo ; `on_move` : la fenêtre a
    /// changé de place.
    pub(super) fn start(
        panel: &NSPanel,
        host: Retained<NSView>,
        on_resize: Box<dyn Fn(NSSize)>,
        on_move: Box<dyn Fn()>,
    ) -> Self {
        let center = NSNotificationCenter::defaultCenter();
        Self(vec![
            observe(&center, "NSWindowDidResizeNotification", panel, move || {
                on_resize(host.bounds().size)
            }),
            observe(&center, "NSWindowDidMoveNotification", panel, move || on_move()),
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
