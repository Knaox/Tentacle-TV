//! La décompression SNAPPY (format « brut », celui des blocs de LevelDB) — lecture seule.
//!
//! Le flux : la longueur décompressée (varint), puis des éléments : un LITTÉRAL (des octets
//! tels quels) ou une COPIE (`longueur` octets repris `décalage` octets en arrière, recouvrement
//! permis). Rien n'est alloué au-delà de la longueur annoncée, plafonnée : une donnée abîmée
//! ne peut ni paniquer ni réserver la mémoire de la machine.

use super::format::{Corrupt, varint64};

/// Un bloc de LevelDB fait 4 Kio d'ordinaire ; Chromium n'en écrit jamais de géant.
const MAX_OUTPUT: u64 = 64 * 1024 * 1024;

pub fn decompress(input: &[u8]) -> Result<Vec<u8>, Corrupt> {
    let (expected, mut at) = varint64(input, 0)?;
    if expected > MAX_OUTPUT {
        return Err(Corrupt("snappy : longueur annoncée démesurée"));
    }
    let expected = expected as usize;
    let mut out = Vec::with_capacity(expected);
    while at < input.len() {
        let tag = input[at];
        at += 1;
        let (length, offset) = match tag & 3 {
            0 => {
                let mut length = usize::from(tag >> 2);
                if length >= 60 {
                    let width = length - 59;
                    let bytes = input.get(at..at + width).ok_or(Corrupt("snappy : littéral tronqué"))?;
                    length = bytes
                        .iter()
                        .rev()
                        .fold(0usize, |acc, byte| (acc << 8) | usize::from(*byte));
                    at += width;
                }
                let length = length + 1;
                let bytes = input.get(at..at + length).ok_or(Corrupt("snappy : littéral tronqué"))?;
                if out.len() + length > expected {
                    return Err(Corrupt("snappy : dépasse la longueur annoncée"));
                }
                out.extend_from_slice(bytes);
                at += length;
                continue;
            }
            1 => {
                let low = *input.get(at).ok_or(Corrupt("snappy : copie tronquée"))?;
                at += 1;
                (
                    usize::from((tag >> 2) & 7) + 4,
                    (usize::from(tag >> 5) << 8) | usize::from(low),
                )
            }
            2 => {
                let bytes = input.get(at..at + 2).ok_or(Corrupt("snappy : copie tronquée"))?;
                at += 2;
                (
                    usize::from(tag >> 2) + 1,
                    usize::from(u16::from_le_bytes([bytes[0], bytes[1]])),
                )
            }
            _ => {
                let bytes = input.get(at..at + 4).ok_or(Corrupt("snappy : copie tronquée"))?;
                at += 4;
                let offset = u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]);
                (usize::from(tag >> 2) + 1, offset as usize)
            }
        };
        if offset == 0 || offset > out.len() {
            return Err(Corrupt("snappy : décalage hors du déjà écrit"));
        }
        if out.len() + length > expected {
            return Err(Corrupt("snappy : dépasse la longueur annoncée"));
        }
        // Octet par octet : une copie peut reprendre ce qu'elle est en train d'écrire.
        let start = out.len() - offset;
        for index in 0..length {
            let byte = out[start + index];
            out.push(byte);
        }
    }
    if out.len() != expected {
        return Err(Corrupt("snappy : longueur différente de l'annonce"));
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::decompress;

    #[test]
    fn a_literal_comes_back_as_is() {
        // 5 octets : un littéral de 5 (tag (5-1) << 2).
        assert_eq!(
            decompress(&[5, 4 << 2, b'h', b'e', b'l', b'l', b'o']).unwrap(),
            b"hello"
        );
    }

    #[test]
    fn copies_reach_back_even_over_what_they_write() {
        // « ab » puis une copie de 6 à 2 en arrière (copie à 1 octet de décalage : tag 01,
        // longueur 6 → (6-4) << 2, décalage 2) : « abababab ».
        let input = [8, 1 << 2, b'a', b'b', 0b01 | (2 << 2), 2];
        assert_eq!(decompress(&input).unwrap(), b"abababab");
        // La même par une copie à 2 octets de décalage (tag 10, longueur 6 → 5 << 2).
        let input = [8, 1 << 2, b'a', b'b', 0b10 | (5 << 2), 2, 0];
        assert_eq!(decompress(&input).unwrap(), b"abababab");
        // Et à 4 octets.
        let input = [8, 1 << 2, b'a', b'b', 0b11 | (5 << 2), 2, 0, 0, 0];
        assert_eq!(decompress(&input).unwrap(), b"abababab");
    }

    #[test]
    fn a_long_literal_carries_its_length_after_the_tag() {
        let text = vec![b'x'; 300];
        // Littéral long : tag 61 << 2 (longueur sur 2 octets), longueur - 1 = 299.
        let mut input = vec![0xAC, 0x02, 61 << 2, 43, 1];
        input.extend_from_slice(&text);
        assert_eq!(decompress(&input).unwrap(), text);
    }

    #[test]
    fn damaged_streams_are_refused_never_a_panic() {
        assert!(decompress(&[]).is_err());
        assert!(decompress(&[5, 4 << 2, b'h']).is_err(), "littéral tronqué");
        assert!(decompress(&[4, 0b01, 1]).is_err(), "copie sans rien derrière");
        assert!(
            decompress(&[3, 4 << 2, b'h', b'e', b'l', b'l', b'o']).is_err(),
            "plus long que l'annonce"
        );
        assert!(
            decompress(&[0xFF, 0xFF, 0xFF, 0xFF, 0x0F]).is_err(),
            "annonce démesurée"
        );
    }
}
