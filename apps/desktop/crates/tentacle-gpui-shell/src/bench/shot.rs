//! La capture de la fenêtre, relue du GPU (`shot`).
use gpui::Window;
use serde_json::Value;
#[cfg(feature = "bench")]
use serde_json::json;

use super::ops::refused;

#[cfg(feature = "bench")]
pub(super) fn shot(window: &Window, path: &str) -> Value {
    match window.render_to_image() {
        Ok(image) => match image.save(path) {
            Ok(()) => json!({ "ok": true, "path": path, "width": image.width(), "height": image.height() }),
            Err(_) => refused("capture_failed"),
        },
        Err(_) => refused("capture_failed"),
    }
}

#[cfg(not(feature = "bench"))]
pub(super) fn shot(_: &Window, _: &str) -> Value {
    refused("no_capture")
}
