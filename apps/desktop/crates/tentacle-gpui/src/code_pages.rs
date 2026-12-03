//! Linux : le CODE qui ne sert plus quitte la mémoire du processus — celui du binaire ET celui des
//! bibliothèques (le pilote graphique en tête).
//!
//! Le texte d'un objet chargé est un mappage de son fichier : chaque page touchée — le lancement en
//! parcourt la plus grande part, une seule fois — reste comptée au processus (RSS, et PSS : la
//! colonne « Mémoire » du Moniteur système) tant que le noyau ne manque pas de mémoire. Mesuré
//! (03/12/2026, accueil, une seule instance) : 36 Mo pour le binaire, et 100 Mo pour les
//! bibliothèques du rendu — le compilateur de shaders de NVIDIA (`libnvidia-gpucomp`, 30 Mo), le
//! LLVM de Mesa (23 Mo, tiré par des pilotes que l'app n'emploie pas), les cœurs OpenGL et EGL du
//! repli de wgpu (20 Mo) : du code parcouru à la création du périphérique, puis plus jamais.
//!
//! `madvise(MADV_DONTNEED)` retire ces pages de la table du processus SANS les sortir du cache du
//! système : le code qui sert encore y revient à son prochain appel par une faute mineure (aucune
//! lecture du disque, seize pages à la fois) ; celui du lancement ne revient pas, et le noyau le
//! reprend quand il veut. C'est ce qu'il fait de lui-même sous pression — ici sans l'attendre.
//!
//! Ne sont visées que les pages qui n'ont RIEN à perdre :
//! - les segments NON inscriptibles (code, constantes) des objets chargés d'un fichier — jamais
//!   leurs données, ni leurs relocalisations (segments inscriptibles, même refermés ensuite) ;
//! - et, page par page, celles qui sont encore la copie du fichier (`/proc/self/pagemap`, bit
//!   « page de fichier ») : une page qu'une bibliothèque a retouchée (le pilote NVIDIA corrige son
//!   propre code au chargement) est devenue une page privée — elle reste où elle est.

/// Rend les pages résidentes du code et des constantes des objets chargés ; les octets RENDUS.
/// `TENTACLE_CODE_RELEASE=off` : rien n'est rendu (le témoin d'une mesure, ou d'un doute) ;
/// `=trace` : chaque rendu est dit au journal.
#[cfg(target_os = "linux")]
pub fn release() -> usize {
    let mode = mode();
    if mode == Some("off") {
        return 0;
    }
    let before = resident_files();
    let mut segments = Vec::with_capacity(512);
    linux::read_only_segments(&mut segments);
    let released = linux::drop_file_pages(&segments);
    if mode == Some("trace") {
        let mb = |bytes: usize| bytes >> 20;
        let (before, after) = (before.map_or(0, mb), resident_files().map_or(0, mb));
        eprintln!(
            "[mémoire] code rendu : {} Mo (fichiers résidents {before} → {after} Mo)",
            mb(released)
        );
    }
    released
}

/// `TENTACLE_CODE_RELEASE`, lue une fois.
#[cfg(target_os = "linux")]
fn mode() -> Option<&'static str> {
    use std::sync::OnceLock;
    static MODE: OnceLock<Option<String>> = OnceLock::new();
    MODE.get_or_init(|| std::env::var("TENTACLE_CODE_RELEASE").ok())
        .as_deref()
}

#[cfg(not(target_os = "linux"))]
pub fn release() -> usize {
    0
}

/// Les pages de FICHIERS résidentes du processus (code, constantes, mémoire partagée), en octets :
/// ce qui regrossit quand du code resert (`allocator::CodeWatch`). `None` hors de Linux.
pub fn resident_files() -> Option<usize> {
    #[cfg(target_os = "linux")]
    {
        // `statm` : taille, résident, PARTAGÉ (fichiers et mémoire partagée)… en pages.
        let statm = std::fs::read_to_string("/proc/self/statm").ok()?;
        let pages: usize = statm.split_whitespace().nth(2)?.parse().ok()?;
        // SAFETY : sans argument à valider.
        let page = usize::try_from(unsafe { libc::sysconf(libc::_SC_PAGESIZE) }).unwrap_or(4096);
        Some(pages * page)
    }
    #[cfg(not(target_os = "linux"))]
    {
        None
    }
}

#[cfg(target_os = "linux")]
mod linux {
    use std::ffi::{CStr, c_int, c_void};
    use std::os::unix::fs::FileExt;

    /// Une entrée de `pagemap` : la page est en mémoire (bit 63) et c'est une page de FICHIER
    /// (bit 61) — pas une copie privée née d'une écriture.
    const PRESENT: u64 = 1 << 63;
    const FILE_PAGE: u64 = 1 << 61;
    /// Les entrées lues d'un coup (512 pages : 2 Mio d'adresses), sur la pile.
    const BATCH: usize = 512;

    fn page_size() -> usize {
        // SAFETY : sans argument à valider.
        usize::try_from(unsafe { libc::sysconf(libc::_SC_PAGESIZE) }).unwrap_or(4096)
    }

    /// Les plages (pages ENTIÈRES) des segments non inscriptibles de chaque objet chargé d'un
    /// fichier : le programme (nom vide) et les bibliothèques (chemin absolu) — ni le vDSO, ni un
    /// objet sans fichier.
    pub(super) fn read_only_segments(found: &mut Vec<(usize, usize)>) {
        unsafe extern "C" fn visit(info: *mut libc::dl_phdr_info, _size: usize, data: *mut c_void) -> c_int {
            // SAFETY : `dl_iterate_phdr` donne un objet valide le temps de l'appel ; `data` est la
            // liste de `read_only_segments`.
            let (info, found) = unsafe { (&*info, &mut *data.cast::<Vec<(usize, usize)>>()) };
            // SAFETY : un nom d'objet est une chaîne C, ou nul.
            let name = (!info.dlpi_name.is_null()).then(|| unsafe { CStr::from_ptr(info.dlpi_name) }.to_bytes());
            if !matches!(name, None | Some([] | [b'/', ..])) {
                return 0;
            }
            let page = page_size();
            for index in 0..usize::from(info.dlpi_phnum) {
                // SAFETY : `dlpi_phdr` porte `dlpi_phnum` en-têtes.
                let header = unsafe { &*info.dlpi_phdr.add(index) };
                if header.p_type != libc::PT_LOAD || header.p_flags & libc::PF_W != 0 {
                    continue;
                }
                // Les pages ENTIÈRES du segment : jamais celle qu'il partage avec son voisin.
                let base = info.dlpi_addr as usize + header.p_vaddr as usize;
                let start = base.next_multiple_of(page);
                let end = (base + header.p_memsz as usize) / page * page;
                if end > start {
                    found.push((start, end));
                }
            }
            0
        }
        // SAFETY : la fonction de rappel ne garde rien au-delà de l'appel.
        unsafe { libc::dl_iterate_phdr(Some(visit), std::ptr::from_mut(found).cast()) };
    }

    /// Rend, dans ces plages, chaque suite de pages résidentes encore copies de leur fichier.
    /// Sans `pagemap` lisible (bac à sable), rien n'est rendu.
    pub(super) fn drop_file_pages(segments: &[(usize, usize)]) -> usize {
        let Ok(pagemap) = std::fs::File::open("/proc/self/pagemap") else {
            return 0;
        };
        let page = page_size();
        let mut released = 0;
        let mut entries = [0u8; BATCH * 8];
        for &(start, end) in segments {
            let mut at = start;
            while at < end {
                let pages = ((end - at) / page).min(BATCH);
                let wanted = &mut entries[..pages * 8];
                if pagemap.read_exact_at(wanted, (at / page * 8) as u64).is_err() {
                    break;
                }
                let mut run: Option<usize> = None;
                for (index, entry) in wanted.as_chunks::<8>().0.iter().enumerate() {
                    let entry = u64::from_ne_bytes(*entry);
                    let droppable = entry & PRESENT != 0 && entry & FILE_PAGE != 0;
                    match (droppable, run) {
                        (true, None) => run = Some(index),
                        (false, Some(first)) => {
                            released += drop_run(at + first * page, (index - first) * page);
                            run = None;
                        }
                        _ => {}
                    }
                }
                if let Some(first) = run {
                    released += drop_run(at + first * page, (pages - first) * page);
                }
                at += pages * page;
            }
        }
        released
    }

    fn drop_run(start: usize, len: usize) -> usize {
        // SAFETY : une plage d'un segment non inscriptible, mappage privé d'un fichier, dont les
        // pages sont encore celles du fichier — rien d'écrit n'y est perdu.
        if unsafe { libc::madvise(start as *mut c_void, len, libc::MADV_DONTNEED) } == 0 {
            len
        } else {
            0
        }
    }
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
        assert!(released > 0, "aucune page de code rendue");
        assert!(after < before, "rien n'a été rendu : {before} → {after} Kio");
        // Le code sert toujours : un calcul qui traverse la bibliothèque standard.
        let words: Vec<String> = (0..1000).map(|n| format!("mot-{n}")).collect();
        assert_eq!(words.iter().map(String::len).sum::<usize>(), 6890);
    }

    #[test]
    fn the_libraries_are_released_too_and_still_answer() {
        let mut segments = Vec::new();
        super::linux::read_only_segments(&mut segments);
        // Le programme a deux segments non inscriptibles au moins (constantes, code), la libc aussi.
        assert!(segments.len() >= 4, "{} segments", segments.len());
        super::release();
        // La libc sert toujours (son code revient du cache du système).
        let now = std::time::SystemTime::now();
        assert!(now.duration_since(std::time::UNIX_EPOCH).is_ok());
        assert_eq!(format!("{:.3}", 2.0f64.sqrt()), "1.414");
    }

    #[test]
    fn a_page_written_privately_keeps_its_content() {
        // Une page de fichier mappée en privé puis ÉCRITE (ce que fait un pilote qui corrige son
        // code) n'est plus une page de fichier : elle ne se rend pas, son contenu demeure.
        use std::io::Write as _;
        let path = std::env::temp_dir().join(format!("tentacle-code-pages-{}", std::process::id()));
        let mut file = std::fs::File::create(&path).expect("fichier d'essai");
        file.write_all(&[7u8; 8192]).expect("écriture");
        drop(file);
        let file = std::fs::File::open(&path).expect("relecture");
        use std::os::fd::AsRawFd as _;
        // SAFETY : un mappage privé de deux pages d'un fichier de deux pages.
        let at = unsafe {
            libc::mmap(
                std::ptr::null_mut(),
                8192,
                libc::PROT_READ | libc::PROT_WRITE,
                libc::MAP_PRIVATE,
                file.as_raw_fd(),
                0,
            )
        };
        assert_ne!(at, libc::MAP_FAILED);
        let bytes = at.cast::<u8>();
        // SAFETY : les deux pages sont mappées en lecture et écriture ; la première est écrite
        // (copie privée), la seconde seulement lue (page du fichier).
        let (first, second) = unsafe {
            bytes.write(42);
            (bytes.read(), bytes.add(4096).read())
        };
        assert_eq!((first, second), (42, 7));
        let released = super::linux::drop_file_pages(&[(at as usize, at as usize + 8192)]);
        assert_eq!(released, 4096, "seule la page restée celle du fichier est rendue");
        // SAFETY : mêmes pages ; la copie privée garde 42, la page du fichier revient à 7.
        let (first, second) = unsafe { (bytes.read(), bytes.add(4096).read()) };
        assert_eq!((first, second), (42, 7));
        // SAFETY : le mappage créé plus haut.
        unsafe { libc::munmap(at, 8192) };
        let _ = std::fs::remove_file(path);
    }
}
