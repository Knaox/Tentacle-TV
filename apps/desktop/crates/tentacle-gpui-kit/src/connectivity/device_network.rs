//! L'APPAREIL a-t-il un réseau ? — le `navigator.onLine` du web et ses évènements `online` / `offline`
//! (`connectivityStore.ts`) : sans lui, la sonde ne sait pas dire « Vous êtes hors ligne » et met tout
//! sur le compte du serveur. Relevé toutes les deux secondes hors du fil de l'interface ; seul un
//! CHANGEMENT part au moteur (`ConnectivityIntent::DeviceOnline`), qui sonde aussitôt.
//!
//! - macOS : `SCNetworkReachability` sur 0.0.0.0, comme Chromium (joignable sans connexion à établir) ;
//! - Linux : une interface levée, hors boucle locale, avec une adresse ni nulle ni de lien local ;
//! - ailleurs (Windows) : rien n'est dit — la sonde garde son verdict d'avant.
//!
//! Banc : `TENTACLE_BENCH_DEVICE_OFFLINE=<fichier>` — tant que le fichier existe, l'appareil est dit
//! sans réseau (rien d'autre ne change : le serveur reste joignable).
use std::time::Duration;

const EVERY: Duration = Duration::from_secs(2);

fn bench_offline() -> bool {
    std::env::var_os("TENTACLE_BENCH_DEVICE_OFFLINE").is_some_and(|path| std::path::Path::new(&path).exists())
}

#[cfg(target_os = "macos")]
fn system_online() -> Option<bool> {
    use std::ffi::c_void;
    #[link(name = "SystemConfiguration", kind = "framework")]
    unsafe extern "C" {
        fn SCNetworkReachabilityCreateWithAddress(
            allocator: *const c_void,
            address: *const libc::sockaddr,
        ) -> *const c_void;
        fn SCNetworkReachabilityGetFlags(target: *const c_void, flags: *mut u32) -> u8;
    }
    #[link(name = "CoreFoundation", kind = "framework")]
    unsafe extern "C" {
        fn CFRelease(object: *const c_void);
    }
    const REACHABLE: u32 = 1 << 1;
    const CONNECTION_REQUIRED: u32 = 1 << 2;
    // SÛRETÉ : l'adresse vit le temps de l'appel ; la cible créée est relâchée une fois lue.
    unsafe {
        let mut zero: libc::sockaddr_in = std::mem::zeroed();
        zero.sin_len = std::mem::size_of::<libc::sockaddr_in>() as u8;
        zero.sin_family = libc::AF_INET as libc::sa_family_t;
        let target = SCNetworkReachabilityCreateWithAddress(std::ptr::null(), (&raw const zero).cast());
        if target.is_null() {
            return None;
        }
        let mut flags = 0u32;
        let read = SCNetworkReachabilityGetFlags(target, &mut flags) != 0;
        CFRelease(target);
        read.then_some(flags & REACHABLE != 0 && flags & CONNECTION_REQUIRED == 0)
    }
}

#[cfg(all(unix, not(target_os = "macos")))]
fn system_online() -> Option<bool> {
    use std::net::{Ipv4Addr, Ipv6Addr};
    // SÛRETÉ : la liste de `getifaddrs` est lue puis rendue par `freeifaddrs`, rien n'en sort.
    unsafe {
        let mut head: *mut libc::ifaddrs = std::ptr::null_mut();
        if libc::getifaddrs(&mut head) != 0 {
            return None;
        }
        let mut found = false;
        let mut cursor = head;
        while !cursor.is_null() && !found {
            let entry = &*cursor;
            let flags = entry.ifa_flags as libc::c_int;
            let up = flags & libc::IFF_UP != 0 && flags & libc::IFF_RUNNING != 0 && flags & libc::IFF_LOOPBACK == 0;
            if up && !entry.ifa_addr.is_null() {
                found = match (*entry.ifa_addr).sa_family as libc::c_int {
                    libc::AF_INET => {
                        let address = &*entry.ifa_addr.cast::<libc::sockaddr_in>();
                        let ip = Ipv4Addr::from(u32::from_be(address.sin_addr.s_addr));
                        !ip.is_unspecified() && !ip.is_link_local()
                    }
                    libc::AF_INET6 => {
                        let address = &*entry.ifa_addr.cast::<libc::sockaddr_in6>();
                        let ip = Ipv6Addr::from(address.sin6_addr.s6_addr);
                        !ip.is_unspecified() && !ip.is_loopback() && ip.segments()[0] & 0xffc0 != 0xfe80
                    }
                    _ => false,
                };
            }
            cursor = entry.ifa_next;
        }
        libc::freeifaddrs(head);
        Some(found)
    }
}

#[cfg(not(unix))]
fn system_online() -> Option<bool> {
    None
}

/// L'appareil a un réseau ; `None` : la plateforme ne sait pas le dire.
pub(crate) fn device_online() -> Option<bool> {
    if bench_offline() {
        return Some(false);
    }
    system_online()
}

pub(crate) const fn every() -> Duration {
    EVERY
}
