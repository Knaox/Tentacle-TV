//! Ce qu'une lecture sait de l'extension (identifiant, hôtes d'images, budget
//! de nœuds), et les IMAGES — pendant exact de `viewMedia.ts`.

use serde_json::Value;

use super::model::{ViewImage, ViewLogo};
use super::path::read_image_source;
use super::read::{get, read_line, read_list, record};

/// Ce qu'une lecture sait de l'extension, et le budget de nœuds qui reste.
pub struct ReadContext {
    pub plugin_id: String,
    pub image_hosts: Vec<String>,
    pub budget: usize,
}

impl ReadContext {
    /// Compte un nœud au budget (épuisé, il le reste).
    pub fn spend(&mut self) {
        self.budget = self.budget.saturating_sub(1);
    }
}

/// Une image : `"<source>"` ou `{ src, alt }`.
pub fn read_image(value: Option<&Value>, context: &ReadContext) -> Option<ViewImage> {
    let object = record(value);
    let source = match object {
        Some(object) => get(object, "src"),
        None => value,
    };
    let (url, auth) = read_image_source(source, &context.plugin_id, &context.image_hosts)?;
    Some(ViewImage {
        url,
        auth,
        alt: object.and_then(|object| read_line(get(object, "alt"), 120)),
    })
}

/// Un logo : un libellé (ses initiales si l'image manque), et son image.
pub fn read_logo(value: &Value, context: &ReadContext) -> Option<ViewLogo> {
    let logo = record(Some(value))?;
    let label = read_line(get(logo, "label"), 40)?;
    Some(ViewLogo {
        label,
        image: read_image(get(logo, "image"), context),
    })
}

/// Les logos d'un élément (6 au plus).
pub fn read_logos(value: Option<&Value>, context: &ReadContext) -> Vec<ViewLogo> {
    read_list(value, 6, |raw| read_logo(raw, context))
}
