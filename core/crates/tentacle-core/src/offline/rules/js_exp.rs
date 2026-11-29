//! `Math.exp` à la manière de V8 : l'algorithme de fdlibm (`ieee754::exp`) —
//! là où `f64::exp` appelle la bibliothèque de la plateforme, qui n'arrondit
//! pas partout pareil (relevé : 7,8 % de derniers bits différents de V8 sur
//! macOS). Une règle qui lisse par une exponentielle rend ainsi le même nombre
//! sur tous les appareils.
//!
//! Le polynôme est évalué en multiplications-additions FUSIONNÉES, comme le
//! V8 de Node sur Apple Silicon : 60 028 valeurs comparées bit pour bit, sans
//! écart. Un V8 compilé sans fusion (x86-64) diffère au dernier bit dans
//! 0,04 % des cas : `Math.exp` n'est pas, au bit près, le même d'une machine
//! à l'autre.

const HALF: [f64; 2] = [0.5, -0.5];
const HUGE: f64 = 1.0e300;
// Les constantes de fdlibm, par leurs BITS : aucune ne dépend d'une relecture décimale.
/// 2^-1000.
const TWO_M1000: f64 = f64::from_bits(0x0170_0000_0000_0000);
/// 2^1023.
const TWO_1023: f64 = f64::from_bits(0x7fe0_0000_0000_0000);
/// 709,78… : au-delà, l'infini.
const OVERFLOW: f64 = f64::from_bits(0x4086_2e42_fefa_39ef);
/// −745,13… : en deçà, zéro.
const UNDERFLOW: f64 = f64::from_bits(0xc087_4910_d52d_3051);
/// ln 2, en deux morceaux : le haut (exact sur ses bits de tête) et le reste.
const LN2_HI: f64 = f64::from_bits(0x3fe6_2e42_fee0_0000);
const LN2_LO: f64 = f64::from_bits(0x3dea_39ef_3579_3c76);
/// 1 / ln 2.
const INV_LN2: f64 = f64::from_bits(0x3ff7_1547_652b_82fe);
const P1: f64 = f64::from_bits(0x3fc5_5555_5555_553e);
const P2: f64 = f64::from_bits(0xbf66_c16c_16be_bd93);
const P3: f64 = f64::from_bits(0x3f11_566a_af25_de2c);
const P4: f64 = f64::from_bits(0xbebb_bd41_c5d2_6bf1);
const P5: f64 = f64::from_bits(0x3e66_3769_72be_a4d0);

/// 2^k, écrit par son exposant (`k` de −1021 à 1023).
fn two_to(k: i32) -> f64 {
    // L'arithmétique non signée de fdlibm : le mot de poids fort, puis 32 zéros.
    #[allow(clippy::cast_sign_loss)]
    let high = 0x3ff0_0000_u32.wrapping_add((k as u32).wrapping_shl(20));
    f64::from_bits(u64::from(high) << 32)
}

/// `Math.exp(x)`.
#[allow(clippy::many_single_char_names)]
pub fn js_exp(x: f64) -> f64 {
    let bits = x.to_bits();
    // Les 32 bits de poids fort, sans le signe : l'ordre de grandeur de |x|.
    #[allow(clippy::cast_possible_truncation)]
    let magnitude = (bits >> 32) as u32 & 0x7fff_ffff;
    let negative = usize::from(bits >> 63 == 1);
    if magnitude >= 0x4086_2e42 {
        // |x| ≥ 709,78… : NaN, infini, débordement.
        if magnitude >= 0x7ff0_0000 {
            if x.is_nan() {
                return x + x;
            }
            return if negative == 0 { x } else { 0.0 };
        }
        if x > OVERFLOW {
            return HUGE * HUGE;
        }
        if x < UNDERFLOW {
            return TWO_M1000 * TWO_M1000;
        }
    }
    // Réduction : x = k·ln2 + r, |r| ≤ 0,5·ln2.
    let (mut hi, mut lo, mut k) = (0.0, 0.0, 0_i32);
    let mut r = x;
    if magnitude > 0x3fd6_2e42 {
        if magnitude < 0x3ff0_a2b2 {
            // V8 rend E pour exp(1) : le calcul ci-dessous en raterait le dernier bit.
            if x == 1.0 {
                return std::f64::consts::E;
            }
            hi = if negative == 0 { x - LN2_HI } else { x + LN2_HI };
            lo = if negative == 0 { LN2_LO } else { -LN2_LO };
            k = if negative == 0 { 1 } else { -1 };
        } else {
            // La conversion de C : vers zéro.
            #[allow(clippy::cast_possible_truncation)]
            let nearest = (INV_LN2 * x + HALF[negative]) as i32;
            k = nearest;
            let t = f64::from(k);
            hi = x - t * LN2_HI;
            lo = t * LN2_LO;
        }
        r = hi - lo;
    } else if magnitude < 0x3e30_0000 && HUGE + x > 1.0 {
        // |x| < 2^-28.
        return 1.0 + x;
    }
    let t = r * r;
    // r − t·(P1 + t·(P2 + t·(P3 + t·(P4 + t·P5)))), chaque étage fusionné.
    let c = (-t).mul_add(t.mul_add(t.mul_add(t.mul_add(t.mul_add(P5, P4), P3), P2), P1), r);
    if k == 0 {
        return 1.0 - ((r * c) / (c - 2.0) - r);
    }
    let y = 1.0 - ((lo - (r * c) / (2.0 - c)) - hi);
    if k >= -1021 {
        if k == 1024 {
            return y * 2.0 * TWO_1023;
        }
        return y * two_to(k);
    }
    y * two_to(k + 1000) * TWO_M1000
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exp_is_that_of_v8_to_the_last_bit() {
        // Relevé sur Node (Apple Silicon) : des valeurs où la bibliothèque de la plateforme rend le voisin.
        let cases: [(f64, f64); 8] = [
            (0.0, 1.0),
            (1.0, std::f64::consts::E),
            (-0.5, 0.606_530_659_712_633_4),
            (-4.552_150_345_407_426, 1.054_450_565_823_324_1e-2),
            (4.172_528_185_881_674_3e-1, 1.517_786_188_994_262_8),
            (-2.950_035e1, 1.542_271_313_756_931_6e-13),
            (4.765_490_287_682_041_5e2, 9.175_157_971_831_672e206),
            (-1.390_230_310_882_907_4e2, 4.198_215_627_191_641e-61),
        ];
        for (x, expected) in cases {
            assert_eq!(js_exp(x).to_bits(), expected.to_bits(), "exp({x:e})");
        }
    }

    #[test]
    fn the_edges_are_those_of_javascript() {
        assert_eq!(js_exp(f64::NEG_INFINITY), 0.0);
        assert_eq!(js_exp(f64::INFINITY), f64::INFINITY);
        assert!(js_exp(f64::NAN).is_nan());
        assert_eq!(js_exp(710.0), f64::INFINITY);
        assert_eq!(js_exp(-746.0), 0.0);
        assert_eq!(js_exp(1e-300), 1.0);
    }
}
