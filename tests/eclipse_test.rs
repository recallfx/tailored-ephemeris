//! Global eclipse detection at six-hour intervals.

use tailored_ephemeris::astrology::{detect_eclipse, EclipseType};
use tailored_ephemeris::julian::julday_greg;

/// Helper: detect eclipse type checking 6-hour intervals across the day,
/// matching the event detector's resolution. Picks the detection with
/// the tightest Sun-Moon orb (closest to exact syzygy).
fn eclipse_at(year: i32, month: u32, day: u32) -> Option<EclipseType> {
    let mut result: Option<EclipseType> = None;
    let mut best_orb = f64::MAX;
    for hour in [0.0, 6.0, 12.0, 18.0] {
        let jd = julday_greg(year, month as i32, day as i32, hour);
        if let Some(info) = detect_eclipse(jd).unwrap() {
            if info.sun_moon_orb < best_orb {
                best_orb = info.sun_moon_orb;
                result = Some(info.eclipse_type);
            }
        }
    }
    result
}

// ========================================================================
// Known solar eclipses (NASA confirmed) — must detect
// ========================================================================

#[test]
fn detects_2024_apr_08_solar_eclipse() {
    assert_eq!(eclipse_at(2024, 4, 8), Some(EclipseType::Solar));
}

#[test]
fn detects_2024_oct_02_solar_eclipse() {
    assert_eq!(eclipse_at(2024, 10, 2), Some(EclipseType::Solar));
}

#[test]
fn detects_2025_mar_29_solar_eclipse() {
    assert_eq!(eclipse_at(2025, 3, 29), Some(EclipseType::Solar));
}

#[test]
fn detects_2025_sep_21_solar_eclipse() {
    assert_eq!(eclipse_at(2025, 9, 21), Some(EclipseType::Solar));
}

#[test]
fn detects_2026_feb_17_solar_eclipse() {
    assert_eq!(eclipse_at(2026, 2, 17), Some(EclipseType::Solar));
}

#[test]
fn detects_2026_aug_12_solar_eclipse() {
    assert_eq!(eclipse_at(2026, 8, 12), Some(EclipseType::Solar));
}

#[test]
fn detects_2027_feb_06_solar_eclipse() {
    assert_eq!(eclipse_at(2027, 2, 6), Some(EclipseType::Solar));
}

#[test]
fn detects_2027_aug_02_solar_eclipse() {
    assert_eq!(eclipse_at(2027, 8, 2), Some(EclipseType::Solar));
}

#[test]
fn detects_2028_jan_26_solar_eclipse() {
    // Annular solar eclipse (new moon)
    assert_eq!(eclipse_at(2028, 1, 26), Some(EclipseType::Solar));
}

#[test]
fn detects_2028_jul_22_solar_eclipse() {
    // Total solar eclipse (new moon)
    assert_eq!(eclipse_at(2028, 7, 22), Some(EclipseType::Solar));
}

// ========================================================================
// NASA/GSFC lunar eclipses 09704–09722, including penumbral events.
// Check every day so an extra date fails even if all real events are found.
// ========================================================================

#[test]
fn dates_match_nasa_catalog() {
    let solar = [
        (2024, 4, 8),
        (2024, 10, 2),
        (2025, 3, 29),
        (2025, 9, 21),
        (2026, 2, 17),
        (2026, 8, 12),
        (2027, 2, 6),
        (2027, 8, 2),
        (2028, 1, 26),
        (2028, 7, 22),
        (2029, 1, 14),
        (2029, 6, 12),
        (2029, 7, 11),
        (2029, 12, 5),
        (2030, 6, 1),
        (2030, 11, 25),
        (2031, 5, 21),
        (2031, 11, 14),
    ]
    .map(|(y, m, d)| julday_greg(y, m, d, 0.));
    let expected = [
        (2024, 3, 25),
        (2024, 9, 18),
        (2025, 3, 14),
        (2025, 9, 7),
        (2026, 3, 3),
        (2026, 8, 28),
        (2027, 2, 20),
        (2027, 7, 18),
        (2027, 8, 17),
        (2028, 1, 12),
        (2028, 7, 6),
        (2028, 12, 31),
        (2029, 6, 26),
        (2029, 12, 20),
        (2030, 6, 15),
        (2030, 12, 9),
        (2031, 5, 7),
        (2031, 6, 5),
        (2031, 10, 30),
    ]
    .map(|(y, m, d)| julday_greg(y, m, d, 0.0));
    let mut jd = julday_greg(2024, 1, 1, 0.0);
    while jd < julday_greg(2032, 1, 1, 0.0) {
        let mut lunar = false;
        let mut sun = false;
        for step in 0..4 {
            let info = detect_eclipse(jd + step as f64 / 4.0).unwrap();
            sun |= info.is_some_and(|e| e.eclipse_type == EclipseType::Solar);
            lunar |= info.is_some_and(|e| e.eclipse_type == EclipseType::Lunar);
        }
        assert_eq!(sun, solar.contains(&jd), "JD {jd}");
        assert_eq!(lunar, expected.contains(&jd), "JD {jd}");
        jd += 1.0;
    }
}

#[test]
fn late_peak_matches_evening_but_not_morning() {
    assert_eq!(
        detect_eclipse(julday_greg(2027, 2, 20, 6.0))
            .unwrap()
            .map(|e| e.eclipse_type),
        None
    );
    assert_eq!(
        detect_eclipse(julday_greg(2027, 2, 20, 23.0))
            .unwrap()
            .unwrap()
            .eclipse_type,
        EclipseType::Lunar
    );
}

// ========================================================================
// False positive regression — regular new/full moons that are NOT eclipses
// ========================================================================

#[test]
fn no_false_positive_2026_mar_19_new_moon() {
    // Regular new moon in Pisces, node ~18.7° away — was a false positive with 18° threshold
    assert_eq!(eclipse_at(2026, 3, 19), None);
}

#[test]
fn no_false_positive_2026_apr_17_new_moon() {
    assert_eq!(eclipse_at(2026, 4, 17), None);
}

#[test]
fn no_false_positive_2026_may_17_new_moon() {
    assert_eq!(eclipse_at(2026, 5, 17), None);
}

#[test]
fn no_false_positive_2026_jun_15_new_moon() {
    assert_eq!(eclipse_at(2026, 6, 15), None);
}

#[test]
fn no_false_positive_2025_jan_29_new_moon() {
    assert_eq!(eclipse_at(2025, 1, 29), None);
}

#[test]
fn no_false_positive_2025_jun_25_new_moon() {
    assert_eq!(eclipse_at(2025, 6, 25), None);
}

#[test]
fn catalog_peaks_and_sampling_agree_for_both_centuries() {
    use tailored_ephemeris::astrology::{eclipse_on_date, get_eclipse_type};
    let mut counts = (0, 0);
    let mut day = julday_greg(1901, 1, 1, 0.);
    while day < julday_greg(2101, 1, 1, 0.) {
        if let Some((peak, kind)) = eclipse_on_date(day).unwrap() {
            assert!((day..day + 1.).contains(&peak));
            assert_eq!(get_eclipse_type(peak).unwrap(), Some(kind));
            assert!((0..4).any(|i| get_eclipse_type(day + i as f64 / 4.).unwrap() == Some(kind)));
            match kind {
                EclipseType::Solar => counts.0 += 1,
                EclipseType::Lunar => counts.1 += 1,
            }
        }
        day += 1.;
    }
    assert_eq!(counts, (452, 457));
}
