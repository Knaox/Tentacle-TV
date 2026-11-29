//! L'heure LOCALE d'un instant (« Fin à 21:42 »), à la façon de `toLocaleTimeString` : heures et
//! minutes. COPIE de `tentacle-gpui-accounts/src/profiles/clock.rs` (une zone ne dépend pas d'une
//! autre) : à remplacer par l'horloge du kit dès qu'elle existe (`besoins/socle.md`).

/// `toLocaleTimeString(locale, { hour: "2-digit", minute: "2-digit" })` à l'heure de l'appareil :
/// « 21:42 » en français, « 09:42 PM » en anglais.
pub fn clock_time(seconds: i64, french: bool) -> String {
    let (hours, minutes) = local_hours_minutes(seconds);
    if french {
        return format!("{hours:02}:{minutes:02}");
    }
    let half = if hours < 12 { "AM" } else { "PM" };
    let twelve = match hours % 12 {
        0 => 12,
        other => other,
    };
    format!("{twelve:02}:{minutes:02} {half}")
}

/// Maintenant, en secondes depuis l'époque.
pub fn now_seconds() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_secs() as i64)
}

#[cfg(unix)]
fn local_hours_minutes(seconds: i64) -> (i32, i32) {
    /// `struct tm` de la libc (les neuf entiers, puis le décalage et le nom du fuseau).
    #[repr(C)]
    struct Tm {
        sec: i32,
        min: i32,
        hour: i32,
        mday: i32,
        mon: i32,
        year: i32,
        wday: i32,
        yday: i32,
        isdst: i32,
        gmtoff: std::ffi::c_long,
        zone: *const std::ffi::c_char,
    }
    unsafe extern "C" {
        fn localtime_r(time: *const i64, out: *mut Tm) -> *mut Tm;
    }
    let mut out = std::mem::MaybeUninit::<Tm>::zeroed();
    // SAFETY : `localtime_r` écrit dans `out` (aux dimensions de `struct tm`) et ne garde rien ;
    // en échec il rend nul et `out` reste à zéro.
    let filled = unsafe { localtime_r(&seconds, out.as_mut_ptr()) };
    if filled.is_null() {
        return utc_hours_minutes(seconds);
    }
    // SAFETY : rempli par `localtime_r` (ou à zéro : des entiers valides).
    let tm = unsafe { out.assume_init() };
    (tm.hour, tm.min)
}

#[cfg(not(unix))]
fn local_hours_minutes(seconds: i64) -> (i32, i32) {
    utc_hours_minutes(seconds)
}

fn utc_hours_minutes(seconds: i64) -> (i32, i32) {
    let day = seconds.rem_euclid(86_400);
    ((day / 3600) as i32, ((day % 3600) / 60) as i32)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_missing_instant_says_nothing_and_utc_reads_the_clock() {
        assert_eq!(utc_hours_minutes(3_600 * 21 + 60 * 40), (21, 40));
        assert_eq!(clock_time(0, true).len(), 5);
        assert!(clock_time(0, false).ends_with('M'));
    }
}
