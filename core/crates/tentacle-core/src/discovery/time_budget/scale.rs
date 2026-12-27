//! L'ÉCHELLE DU TEMPS : cinq minutes à la fois tant qu'on parle d'épisodes, dix pour les films, puis un quart
//! d'heure — la main vise juste là où sont les titres. Le bout est toujours le même, « 3 h 50 et plus » : il n'y a
//! plus de limite, les films les plus longs compris. Tout est PUR.

/// Le bout de la glissière, en minutes : ce temps, ou n'importe lequel au-delà.
pub const TOP: i64 = 230;

/// `(jusqu'à, de combien)` : les crans, du plus fin au plus large.
const STEPS: [(i64, i64); 4] = [(60, 5), (150, 10), (210, 15), (TOP, 20)];

/// Les repères écrits sous la piste.
pub const MARKS: [i64; 6] = [30, 60, 90, 120, 180, TOP];

/// Tous les temps que la glissière sait dire.
pub fn stops() -> Vec<i64> {
    let mut stops = Vec::new();
    let mut at = 0;
    for (until, step) in STEPS {
        while at < until {
            at += step;
            stops.push(at);
        }
    }
    stops
}

/// Le cran le plus proche d'un temps gardé (une ancienne valeur, un repère).
pub fn stop_of(minutes: f32) -> usize {
    let far = |stop: &i64| (*stop as f32 - minutes).abs();
    let stops = stops();
    (0..stops.len())
        .min_by(|a, b| far(&stops[*a]).total_cmp(&far(&stops[*b])))
        .unwrap_or(0)
}

/// Le temps de ce cran.
pub fn minutes_at(stop: usize) -> i64 {
    stops().get(stop).copied().unwrap_or(TOP)
}

/// Au bout : tout tient.
pub fn endless(minutes: f32) -> bool {
    minutes >= TOP as f32
}

/// Où est ce temps sur la piste, de 0 à 1.
pub fn share_of(minutes: i64) -> f32 {
    stop_of(minutes as f32) as f32 / (stops().len() - 1) as f32
}

/// La première rangée à montrer quand toutes ne tiennent pas : celle qui garde à l'écran les plus longs titres
/// possibles, et une rangée de ceux qui ne le sont pas encore.
pub fn first_row(fitting: usize, total: usize, columns: usize, rows: usize) -> usize {
    let (columns, all) = (columns.max(1), total.div_ceil(columns.max(1)));
    let last = (fitting.div_ceil(columns) + 1).min(all);
    last.saturating_sub(rows)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_slider_is_fine_for_episodes_and_ends_at_three_fifty() {
        let stops = stops();
        assert_eq!((stops[0], stops[11], stops[12]), (5, 60, 70));
        assert_eq!(stops.last(), Some(&TOP));
        assert!(stops.is_sorted() && stops.len() == 26);
        // Chaque repère est un cran, et le temps d'office aussi.
        assert!(MARKS.iter().chain(&[100]).all(|mark| stops.contains(mark)));
    }

    #[test]
    fn a_time_kept_before_finds_its_stop() {
        assert_eq!(minutes_at(stop_of(100.0)), 100);
        assert_eq!(minutes_at(stop_of(85.0)), 80);
        // L'ancienne glissière allait jusqu'à cinq heures.
        assert_eq!(minutes_at(stop_of(300.0)), TOP);
        assert!(endless(230.0) && !endless(210.0));
        assert_eq!((share_of(5), share_of(TOP)), (0.0, 1.0));
    }

    #[test]
    fn the_rows_follow_the_time_down_to_the_longest_titles() {
        // 45 titres sur 5 rangées de 9, trois à l'écran.
        assert_eq!(first_row(0, 45, 9, 3), 0);
        assert_eq!(first_row(18, 45, 9, 3), 0);
        assert_eq!(first_row(19, 45, 9, 3), 1);
        assert_eq!(first_row(45, 45, 9, 3), 2);
        // Tout tient à l'écran : rien ne bouge.
        assert_eq!(first_row(20, 20, 9, 3), 0);
        assert_eq!(first_row(0, 0, 9, 3), 0);
    }
}
