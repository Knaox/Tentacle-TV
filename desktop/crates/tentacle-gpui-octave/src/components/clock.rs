//! Le décalage de l'heure LOCALE sur UTC, en minutes (`-new Date().getTimezoneOffset()`) : le mot
//! d'accueil dépend du moment de la journée. Le kit n'a pas encore de dates (`besoins/socle.md`) ;
//! ici, l'horloge du système (même façon que `tentacle-gpui-accounts`, `profiles/clock.rs`).

#[cfg(unix)]
pub fn offset_minutes() -> i64 {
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
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_secs() as i64);
    let mut out = std::mem::MaybeUninit::<Tm>::zeroed();
    // SAFETY : `localtime_r` écrit dans `out` (aux dimensions de `struct tm`) et ne garde rien ;
    // en échec il rend nul et `out` reste à zéro.
    let filled = unsafe { localtime_r(&now, out.as_mut_ptr()) };
    if filled.is_null() {
        return 0;
    }
    // SAFETY : rempli par `localtime_r`.
    let tm = unsafe { out.assume_init() };
    // `c_long` vaut `i64` ici mais `i32` ailleurs : la conversion reste.
    #[allow(clippy::useless_conversion)]
    let offset = i64::from(tm.gmtoff);
    offset / 60
}

#[cfg(not(unix))]
pub fn offset_minutes() -> i64 {
    0
}
