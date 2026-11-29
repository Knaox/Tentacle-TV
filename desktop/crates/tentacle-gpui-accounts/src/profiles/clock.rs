//! L'heure LOCALE d'un instant (« Réessayez à 21:40 »), à la façon de `toLocaleTimeString` : heures
//! et minutes. Le kit n'a pas encore de dates (`besoins/socle.md`) ; ici, l'horloge du système.

/// `HH:MM` à l'heure de l'appareil ; rien si l'instant manque.
pub fn clock_time(ms: Option<i64>) -> String {
    ms.map(|ms| local_hours_minutes(ms.div_euclid(1000)))
        .map(|(hours, minutes)| format!("{hours:02}:{minutes:02}"))
        .unwrap_or_default()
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
        assert_eq!(clock_time(None), "");
        assert_eq!(utc_hours_minutes(3_600 * 21 + 60 * 40), (21, 40));
        assert_eq!(clock_time(Some(0)).len(), 5);
    }
}
