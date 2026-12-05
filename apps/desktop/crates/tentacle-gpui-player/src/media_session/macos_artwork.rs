//! macOS : la pochette de « À l'écoute » — une `MPMediaItemArtwork` faite d'une image encodée.

use block2::RcBlock;
use objc2::rc::{Allocated, Retained, autoreleasepool};
use objc2::runtime::AnyObject;
use objc2::{class, msg_send};

/// Une `MPMediaItemArtwork` d'une image encodée (JPEG, PNG) : AppKit la décode, le bloc la rend à
/// toute taille demandée (le système la met à l'échelle).
pub(super) fn artwork_of(bytes: &[u8]) -> Option<Retained<AnyObject>> {
    autoreleasepool(|_| {
        // SÛRETÉ : `NSData` recopie les octets ; `NSImage initWithData:` rend nil sur une image
        // illisible ; `MPMediaItemArtwork` garde le bloc, qui garde l'image.
        unsafe {
            let data: Retained<AnyObject> = msg_send![
                class!(NSData),
                dataWithBytes: bytes.as_ptr().cast::<std::ffi::c_void>(),
                length: bytes.len()
            ];
            let alloc: Allocated<AnyObject> = msg_send![class!(NSImage), alloc];
            let image: Option<Retained<AnyObject>> = msg_send![alloc, initWithData: &*data];
            let image = image?;
            let size: objc2_foundation::NSSize = msg_send![&*image, size];
            let kept = image.clone();
            let provider = RcBlock::new(move |_: objc2_foundation::NSSize| -> *mut AnyObject {
                Retained::as_ptr(&kept).cast_mut()
            });
            let alloc: Allocated<AnyObject> = msg_send![class!(MPMediaItemArtwork), alloc];
            let artwork: Option<Retained<AnyObject>> = msg_send![
                alloc,
                initWithBoundsSize: size,
                requestHandler: &*provider
            ];
            artwork
        }
    })
}
