//! Le tri du texte sur le web : `Intl.Collator`.

use std::cmp::Ordering;

use tentacle_core::host::{TextCollation, TextSensitivity};
use wasm_bindgen::JsValue;

use crate::bridge::{Collator, ranks_by};

/// `Intl.Collator` du navigateur : la parité exacte avec l'ancien web.
pub struct IntlCollator;

impl Collator for IntlCollator {
    fn ranks(&self, keys: &[String], collation: &TextCollation) -> Vec<u32> {
        let options = js_sys::Object::new();
        if let Some(sensitivity) = collation.sensitivity {
            let name = match sensitivity {
                TextSensitivity::Base => "base",
                TextSensitivity::Accent => "accent",
                TextSensitivity::Case => "case",
                TextSensitivity::Variant => "variant",
            };
            let _ = js_sys::Reflect::set(&options, &"sensitivity".into(), &name.into());
        }
        if collation.numeric {
            let _ = js_sys::Reflect::set(&options, &"numeric".into(), &JsValue::TRUE);
        }
        let locales = js_sys::Array::new();
        if let Some(locale) = &collation.locale {
            locales.push(&JsValue::from_str(locale));
        }
        let collator = js_sys::Intl::Collator::new(&locales, &options);
        let compare = collator.compare();
        ranks_by(keys, |a, b| {
            let order = compare
                .call2(&JsValue::NULL, &JsValue::from_str(a), &JsValue::from_str(b))
                .ok()
                .and_then(|value| value.as_f64())
                .unwrap_or(0.0);
            order.partial_cmp(&0.0).unwrap_or(Ordering::Equal)
        })
    }
}
