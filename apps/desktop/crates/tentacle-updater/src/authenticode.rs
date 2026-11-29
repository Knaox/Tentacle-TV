//! Windows : QUI a signé un exécutable (Authenticode). La copie préparée d'une mise à jour
//! doit porter une signature VALIDE du même éditeur que l'app en cours — le pendant du
//! contrôle d'équipe de macOS (`verify.rs`). L'empreinte de l'archive, elle, est déjà
//! tenue par le manifeste signé : ce contrôle garde la copie pendant qu'elle ATTEND sur le
//! disque, et refuse une archive publiée sans signature.
//!
//! - `publisher_verdict` : la décision, PURE (éprouvée sur toute machine) ;
//! - `publisher` : la lecture par `WinVerifyTrust`, Windows seulement — compilée en
//!   croisé, JAMAIS exécutée à ce jour (`packaging/A-TESTER-MISE-A-JOUR.md`).

/// Ce que vaut l'éditeur trouvé sur un fichier de la copie préparée, face à celui de
/// l'app en cours. `expected` vide : l'app en cours n'est pas signée (construction de
/// développement, banc) — rien n'est exigé, comme pour une app ad hoc sur macOS.
pub fn publisher_verdict(found: Option<&str>, expected: &str) -> Result<(), &'static str> {
    if expected.is_empty() {
        return Ok(());
    }
    match found {
        // Le nom du sujet, à l'identique : ni casse repliée, ni espace toléré.
        Some(name) if name == expected => Ok(()),
        Some(_) => Err("signature-team"),
        None => Err("signature"),
    }
}

/// L'éditeur d'un fichier : le nom du sujet de son certificat de signature, si la
/// signature Authenticode est VALIDE et remonte à une racine de confiance de la machine ;
/// `None` : non signé, altéré, chaîne refusée.
///
/// Sans interface et SANS RÉSEAU (ni révocation en ligne, ni récupération de certificat) :
/// une mise à jour ne dépend jamais d'un serveur tiers, et ne bloque pas hors ligne.
#[cfg(windows)]
pub fn publisher(file: &std::path::Path) -> Option<String> {
    use std::os::windows::ffi::OsStrExt;
    use std::ptr::null_mut;

    use windows_sys::Win32::Foundation::INVALID_HANDLE_VALUE;
    use windows_sys::Win32::Security::WinTrust::{
        WINTRUST_ACTION_GENERIC_VERIFY_V2, WINTRUST_DATA, WINTRUST_FILE_INFO, WTD_CACHE_ONLY_URL_RETRIEVAL,
        WTD_CHOICE_FILE, WTD_REVOKE_NONE, WTD_STATEACTION_CLOSE, WTD_STATEACTION_VERIFY, WTD_UI_NONE, WinVerifyTrust,
    };

    let path: Vec<u16> = file.as_os_str().encode_wide().chain(Some(0)).collect();
    let mut info = WINTRUST_FILE_INFO {
        cbStruct: size_of::<WINTRUST_FILE_INFO>() as u32,
        pcwszFilePath: path.as_ptr(),
        hFile: null_mut(),
        pgKnownSubject: null_mut(),
    };
    let mut data = WINTRUST_DATA {
        cbStruct: size_of::<WINTRUST_DATA>() as u32,
        dwUIChoice: WTD_UI_NONE,
        fdwRevocationChecks: WTD_REVOKE_NONE,
        dwUnionChoice: WTD_CHOICE_FILE,
        dwStateAction: WTD_STATEACTION_VERIFY,
        dwProvFlags: WTD_CACHE_ONLY_URL_RETRIEVAL,
        ..Default::default()
    };
    data.Anonymous.pFile = &mut info;
    let mut action = WINTRUST_ACTION_GENERIC_VERIFY_V2;
    // Tout passe désormais par ce pointeur : l'appel écrit dans la structure (son état).
    let data: *mut WINTRUST_DATA = &raw mut data;
    // SAFETY : la structure, `info`, `path` et `action` vivent jusqu'à la fermeture de
    // l'état, plus bas ; les tailles sont celles des structures ; aucune fenêtre.
    let status = unsafe { WinVerifyTrust(INVALID_HANDLE_VALUE, &mut action, data.cast()) };
    // Zéro : signature valide ET chaîne de confiance. Tout autre code : refusé.
    let name = if status == 0 {
        // SAFETY : l'état rendu par une vérification réussie, pas encore fermé.
        unsafe { signer_name((*data).hWVTStateData) }
    } else {
        None
    };
    // SAFETY : la même structure, toujours vivante ; ferme l'état ouvert par la
    // vérification (toujours, même refusée).
    unsafe {
        (*data).dwStateAction = WTD_STATEACTION_CLOSE;
        WinVerifyTrust(INVALID_HANDLE_VALUE, &mut action, data.cast());
    }
    name
}

/// Le nom du sujet du certificat du premier signataire de l'état d'une vérification.
///
/// # Safety
/// `state` est l'état (`hWVTStateData`) d'un `WinVerifyTrust` réussi, pas encore fermé.
#[cfg(windows)]
unsafe fn signer_name(state: windows_sys::Win32::Foundation::HANDLE) -> Option<String> {
    use windows_sys::Win32::Security::Cryptography::{CERT_NAME_SIMPLE_DISPLAY_TYPE, CertGetNameStringW};
    use windows_sys::Win32::Security::WinTrust::{
        WTHelperGetProvCertFromChain, WTHelperGetProvSignerFromChain, WTHelperProvDataFromStateData,
    };

    // SAFETY : l'état est valide (contrat de la fonction) ; chaque pointeur rendu est
    // contrôlé avant d'être suivi, et appartient à l'état (rien à libérer ici).
    unsafe {
        let provider = WTHelperProvDataFromStateData(state);
        if provider.is_null() {
            return None;
        }
        let signer = WTHelperGetProvSignerFromChain(provider, 0, 0, 0);
        if signer.is_null() {
            return None;
        }
        // Le premier certificat de la chaîne du signataire : celui qui a signé.
        let leaf = WTHelperGetProvCertFromChain(signer, 0);
        if leaf.is_null() || (*leaf).pCert.is_null() {
            return None;
        }
        let mut name = [0_u16; 512];
        let length = CertGetNameStringW(
            (*leaf).pCert,
            CERT_NAME_SIMPLE_DISPLAY_TYPE,
            0,
            std::ptr::null(),
            name.as_mut_ptr(),
            name.len() as u32,
        ) as usize;
        // La longueur compte le zéro final : 1 = aucun nom.
        (length > 1 && length <= name.len()).then(|| String::from_utf16_lossy(&name[..length - 1]))
    }
}

#[cfg(test)]
mod tests {
    use super::publisher_verdict;

    #[test]
    fn une_app_non_signee_n_exige_rien() {
        assert_eq!(publisher_verdict(None, ""), Ok(()));
        assert_eq!(publisher_verdict(Some("Quelqu'un"), ""), Ok(()));
    }

    #[test]
    fn le_meme_editeur_passe_et_lui_seul() {
        assert_eq!(publisher_verdict(Some("Tentacle SAS"), "Tentacle SAS"), Ok(()));
        assert_eq!(
            publisher_verdict(Some("Tentacle SAS "), "Tentacle SAS"),
            Err("signature-team")
        );
        assert_eq!(
            publisher_verdict(Some("tentacle sas"), "Tentacle SAS"),
            Err("signature-team")
        );
        assert_eq!(
            publisher_verdict(Some("Un Autre"), "Tentacle SAS"),
            Err("signature-team")
        );
    }

    #[test]
    fn une_copie_sans_signature_valide_est_refusee() {
        assert_eq!(publisher_verdict(None, "Tentacle SAS"), Err("signature"));
    }
}
