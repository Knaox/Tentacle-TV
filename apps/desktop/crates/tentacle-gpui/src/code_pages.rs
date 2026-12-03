//! Linux : le CODE du binaire qui ne sert plus quitte la mémoire du processus.
//!
//! Le texte du binaire (~70 Mo) est un mappage de son fichier : chaque page touchée — le lancement
//! en parcourt la plus grande part, une seule fois — reste comptée au processus (RSS, et PSS : la
//! colonne « Mémoire » du Moniteur système) tant que le noyau ne manque pas de mémoire. Mesuré
//! (03/12/2026) : 50 Mo à l'écran de connexion, 62 à l'accueil.
//!
//! `madvise(MADV_DONTNEED)` retire ces pages de la table du processus SANS les sortir du cache du
//! système : le code qui sert encore y revient à son prochain appel par une faute mineure (aucune
//! lecture du disque, seize pages à la fois) ; celui du lancement ne revient pas, et le noyau le
//! reprend quand il veut. C'est ce qu'il fait de lui-même sous pression — ici sans l'attendre.
//!
//! Seuls les segments EXÉCUTABLES et non inscriptibles du binaire lui-même sont visés : jamais
//! écrits, ils n'ont rien à perdre (une page modifiée d'un mappage privé, elle, reviendrait à son
//! contenu du fichier). Ni ses données, ni les bibliothèques — celles du pilote graphique se
//! retouchent elles-mêmes.

/// Rend les pages résidentes du code du binaire ; les octets VISÉS (la taille des segments).
#[cfg(target_os = "linux")]
pub fn release() -> usize {
    use std::ffi::{c_int, c_void};

    /// Appelée pour chaque objet chargé ; le premier est le programme (nom vide) : on s'y arrête.
    unsafe extern "C" fn visit(info: *mut libc::dl_phdr_info, _size: usize, data: *mut c_void) -> c_int {
        // SAFETY : `dl_iterate_phdr` donne un objet valide le temps de l'appel ; `data` est le
        // compteur de `release`.
        let (info, released) = unsafe { (&*info, &mut *data.cast::<usize>()) };
        // SAFETY : sans argument à valider.
        let page = usize::try_from(unsafe { libc::sysconf(libc::_SC_PAGESIZE) }).unwrap_or(4096);
        for index in 0..usize::from(info.dlpi_phnum) {
            // SAFETY : `dlpi_phdr` porte `dlpi_phnum` en-têtes.
            let header = unsafe { &*info.dlpi_phdr.add(index) };
            let executable = header.p_flags & libc::PF_X != 0 && header.p_flags & libc::PF_W == 0;
            if header.p_type != libc::PT_LOAD || !executable {
                continue;
            }
            // Les pages ENTIÈRES du segment : jamais celle qu'il partage avec son voisin.
            let base = info.dlpi_addr as usize + header.p_vaddr as usize;
            let start = base.next_multiple_of(page);
            let end = (base + header.p_memsz as usize) / page * page;
            // SAFETY : une plage de notre propre texte, mappage privé d'un fichier jamais écrit.
            if end > start && unsafe { libc::madvise(start as *mut c_void, end - start, libc::MADV_DONTNEED) } == 0 {
                *released += end - start;
            }
        }
        1
    }

    let mut released = 0usize;
    // SAFETY : la fonction de rappel ne garde rien au-delà de l'appel.
    unsafe { libc::dl_iterate_phdr(Some(visit), (&raw mut released).cast()) };
    released
}

#[cfg(not(target_os = "linux"))]
pub fn release() -> usize {
    0
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    /// Les pages de FICHIERS résidentes du processus, en Kio (`RssFile`).
    fn resident_file_kb() -> usize {
        let status = std::fs::read_to_string("/proc/self/status").expect("/proc/self/status");
        let line = status
            .lines()
            .find(|line| line.starts_with("RssFile:"))
            .expect("RssFile");
        line.split_whitespace()
            .nth(1)
            .and_then(|kb| kb.parse().ok())
            .expect("Kio")
    }

    #[test]
    fn released_code_leaves_the_process_and_comes_back_when_called() {
        let before = resident_file_kb();
        let released = super::release();
        let after = resident_file_kb();
        assert!(released > 0, "aucun segment exécutable trouvé");
        assert!(after < before, "rien n'a été rendu : {before} → {after} Kio");
        // Le code sert toujours : un calcul qui traverse la bibliothèque standard.
        let words: Vec<String> = (0..1000).map(|n| format!("mot-{n}")).collect();
        assert_eq!(words.iter().map(String::len).sum::<usize>(), 6890);
    }
}
