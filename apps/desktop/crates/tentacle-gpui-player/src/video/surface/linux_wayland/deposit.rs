//! NOTRE DÉPÔT de la surface où mpv dessine : jamais au milieu du sien (25/12).
//!
//! La taille montrée (`wp_viewport`) est un état de cette surface : la changer demande un `commit`, fait par le fil de
//! l'interface — à chaque image d'un envol ou d'un tirage. Mais mpv y envoie ses images d'un AUTRE fil, en quatre
//! demandes : point d'attente, point de rendu, tampon, `commit` (synchronisation explicite, `wp_linux_drm_syncobj`).
//! Le nôtre tombé entre elles déposait un état incomplet — « explicit sync is used, but no release point is set » —, le
//! compositeur coupait la connexion et l'app tombait : une ouverture de l'incrustation sur cent environ. Le vidage
//! accusait le pilote graphique, qui n'y était pour rien.
//!
//! Le noyau dit ce que fait un fil (`/proc/self/task/<fil>/syscall`, 6 µs) : celui de mpv DORT presque tout le temps, en
//! attendant l'heure de l'image. Endormi, il n'envoie rien, et il lui faut bien plus que le temps de notre dépôt pour se
//! réveiller et commencer. Éveillé, on attend qu'il se rendorme. Ce n'est pas un verrou : un vrai demanderait de
//! retoucher notre libmpv, pour en partager un avec elle.

use std::fs::File;
use std::os::unix::fs::FileExt as _;
use std::time::{Duration, Instant};

use super::WaylandSurface;
use super::parts::Parts;

/// Dessiner puis envoyer une image prend 1 à 6 ms ; un fil occupé plus longtemps ne nous retient pas.
const PATIENCE: Duration = Duration::from_millis(12);
/// Un cœur né entre-temps a son propre fil : la liste se refait à ce rythme.
const KNOWN_FOR: Duration = Duration::from_millis(500);
/// Le nom que mpv donne au fil de sa sortie vidéo (le pilote en fait naître d'autres, qui en héritent).
const NAME: &str = "vo";

/// Les fils qui peuvent être en train d'envoyer une image.
#[derive(Default)]
pub(super) struct Sender {
    threads: Vec<File>,
    listed: Option<Instant>,
}

impl Sender {
    fn list(&mut self) {
        if self.listed.is_some_and(|at| at.elapsed() < KNOWN_FOR) {
            return;
        }
        self.listed = Some(Instant::now());
        self.threads = std::fs::read_dir("/proc/self/task")
            .into_iter()
            .flatten()
            .flatten()
            .filter(|task| std::fs::read_to_string(task.path().join("comm")).is_ok_and(|name| name.trim() == NAME))
            .filter_map(|task| File::open(task.path().join("syscall")).ok())
            .collect();
    }

    /// L'un d'eux est-il éveillé ? Un fil parti, ou un noyau qui ne le dit pas : on ne retient rien.
    fn awake(&self) -> bool {
        self.threads.iter().any(|thread| {
            let mut said = [0u8; 160];
            let read = thread.read_at(&mut said, 0).unwrap_or(0);
            read > 0 && !asleep(&said[..read])
        })
    }

    /// Attend que l'image en cours soit partie.
    fn wait(&mut self) {
        self.list();
        let since = Instant::now();
        while self.awake() && since.elapsed() < PATIENCE {
            std::thread::sleep(Duration::from_micros(50));
        }
    }
}

/// Ce que le noyau dit d'un fil : « running », ou le numéro de l'appel où il attend. Seules les attentes d'un signal
/// comptent pour du sommeil — jamais un envoi, une commande au pilote, une pause au milieu des demandes. PUR.
fn asleep(said: &[u8]) -> bool {
    let call = said.split(|byte| *byte == b' ').next().unwrap_or_default();
    let Some(call) = std::str::from_utf8(call)
        .ok()
        .and_then(|call| call.trim().parse::<libc::c_long>().ok())
    else {
        return false;
    };
    #[cfg(target_arch = "x86_64")]
    if call == libc::SYS_poll {
        return true;
    }
    call == libc::SYS_futex || call == libc::SYS_ppoll
}

impl WaylandSurface {
    /// Dépose l'état en attente de la surface de mpv, hors de ses envois à lui.
    pub(super) fn deposit(&self, parts: &Parts) {
        self.sender.borrow_mut().wait();
        parts.child.commit();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_thread_that_waits_for_a_signal_is_asleep() {
        let said = |call: libc::c_long| format!("{call} 0x7f00 0x89 0x0 0x0 0x0 0x0 0x7ffd 0x7f01\n");
        assert!(asleep(said(libc::SYS_futex).as_bytes()));
        assert!(asleep(said(libc::SYS_ppoll).as_bytes()));
        assert!(!asleep(b"running\n"), "il dessine, ou il envoie");
        assert!(!asleep(said(libc::SYS_sendmsg).as_bytes()), "il envoie");
        assert!(!asleep(said(libc::SYS_ioctl).as_bytes()), "il parle au pilote");
        assert!(
            !asleep(said(libc::SYS_clock_nanosleep).as_bytes()),
            "arrêté entre deux demandes"
        );
    }

    #[test]
    fn the_kernel_tells_what_a_thread_of_ours_does() {
        let (tell, told) = std::sync::mpsc::channel::<()>();
        let thread = std::thread::Builder::new()
            .name(NAME.into())
            .spawn(move || told.recv())
            .unwrap();
        let mut sender = Sender::default();
        let until = Instant::now() + Duration::from_secs(5);
        while (sender.threads.is_empty() || sender.awake()) && Instant::now() < until {
            sender.listed = None;
            sender.list();
        }
        assert_eq!(sender.threads.len(), 1);
        assert!(!sender.awake(), "il attend : on peut déposer");
        drop(tell);
        let _ = thread.join();
        // Rendu à qui l'attendait, un fil met encore un instant à quitter la liste du noyau.
        let until = Instant::now() + Duration::from_secs(5);
        while sender.awake() && Instant::now() < until {
            std::thread::yield_now();
        }
        assert!(!sender.awake(), "parti, il ne retient personne");
    }
}
