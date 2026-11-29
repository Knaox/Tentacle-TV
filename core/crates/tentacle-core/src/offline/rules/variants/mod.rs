//! Les VARIANTES d'un titre gardé : l'original, l'Allégé et ses presets, et ce
//! que chaque moteur de l'appareil lit tel quel.

mod offline_variants;
mod platform_support;
mod presets;

pub use offline_variants::{
    OfflineExclusionReason, OfflineVariantAudio, OfflineVariantCard, OfflineVariantExclusion, OfflineVariantItem,
    OfflineVariantKind, OfflineVariantPlan, OfflineVariantReason, OfflineVariantSource, OfflineVariantStream,
    REMUX_PRESET, offline_variants_for,
};
pub use platform_support::{
    OfflinePlatformMediaSupport, android_local_support, android_mpv_support, android_native_support, ios_local_support,
    ios_mpv_support, ios_native_support, support_list, supports_token, union_support,
};
pub use presets::{LIGHT_PRESETS, OfflineLightPreset, estimate_light_size_bytes};

#[cfg(test)]
mod tests;
