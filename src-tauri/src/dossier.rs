//! Jauge d'un dossier : 100 % quand une étape est cochée, descend en ligne droite ensuite.
//! Un dossier sans prochaine étape a en plus un délai court pour en recevoir une.

pub const DAY_MS: f64 = 86_400_000.0;

/// Niveau en % (0 à 100) selon le temps écoulé depuis la dernière activation.
pub fn level(last_active: u64, now: u64, decay_pct_per_day: f64) -> f64 {
    let days = now.saturating_sub(last_active) as f64 / DAY_MS;
    (100.0 - days * decay_pct_per_day.max(0.0)).clamp(0.0, 100.0)
}

/// Millisecondes avant que le dossier soit perdu.
pub fn ms_left(last_active: u64, now: u64, decay_pct_per_day: f64) -> u64 {
    if decay_pct_per_day <= 0.0 {
        return u64::MAX;
    }
    let total = (100.0 / decay_pct_per_day * DAY_MS) as u64;
    (last_active + total).saturating_sub(now)
}

/// Niveau et temps restant, en tenant compte du délai « sans prochaine étape ».
/// `empty_since` : depuis quand le dossier n'a plus d'étape (None s'il en a une).
pub fn state(last_active: u64, now: u64, decay: f64, empty_since: Option<u64>, nostep_hours: f64) -> (f64, u64) {
    let (mut lvl, mut left) = (level(last_active, now, decay), ms_left(last_active, now, decay));
    if let Some(es) = empty_since {
        let total = (nostep_hours.max(0.0) * 3_600_000.0) as u64;
        let l2 = (es + total).saturating_sub(now);
        left = left.min(l2);
        lvl = lvl.min(if total == 0 { 0.0 } else { 100.0 * l2 as f64 / total as f64 });
    }
    (lvl, left)
}

#[cfg(test)]
mod tests {
    use super::*;
    const D: u64 = 86_400_000;

    #[test]
    fn plein_a_l_activation() {
        assert_eq!(level(1000, 1000, 10.0), 100.0);
    }
    #[test]
    fn dix_pourcent_par_jour() {
        assert!((level(0, 3 * D, 10.0) - 70.0).abs() < 1e-9);
    }
    #[test]
    fn perdu_apres_dix_jours() {
        assert_eq!(level(0, 10 * D, 10.0), 0.0);
        assert_eq!(level(0, 30 * D, 10.0), 0.0);
        assert_eq!(ms_left(0, 4 * D, 10.0), 6 * D);
    }
    #[test]
    fn sans_etape_un_jour() {
        let (l, left) = state(0, 6 * 3_600_000, 10.0, Some(0), 24.0);
        assert_eq!(left, 18 * 3_600_000);
        assert!((l - 75.0).abs() < 1e-9);
        assert_eq!(state(0, D, 10.0, Some(0), 24.0), (0.0, 0));
        // Avec une étape : seul le déclin normal compte
        assert_eq!(state(0, D, 10.0, None, 24.0).1, 9 * D);
    }
    #[test]
    fn declin_nul() {
        assert_eq!(level(0, 365 * D, 0.0), 100.0);
    }
}
