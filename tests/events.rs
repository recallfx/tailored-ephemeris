use tailored_ephemeris::{astrology::*, events::*, *};

// Reference crossings from Swiss Ephemeris 2.10.03 (Moshier), UT.
const JAN: f64 = 2461406.5; // 2027-01-01

#[test]
fn lunar_events_and_wrap() {
    for (angle, peak) in [
        (0., 2461413.3502943153),
        (90., 2461421.3573224475),
        (180., 2461428.0120560043),
        (270., 2461434.955196802),
    ] {
        let t = next_moon_phase(JAN, angle).unwrap();
        assert!((t - peak).abs() * 86400. < 30.);
        assert!(next_moon_phase(t, angle).unwrap() > t + 28.);
    }
    assert_eq!(get_moon_phase(0., 179.99), MoonPhase::FullMoon);
    assert_eq!(get_moon_phase(0., 224.99), MoonPhase::WaningGibbous);
    assert_eq!(get_moon_phase(1., 359.), MoonPhase::NewMoon);
    assert!(next_moon_phase(JAN, 360.).is_err());
}

#[test]
fn station_ingress_and_aspect_times() {
    let station = next_station(JAN, Planet::Mercury, 60.).unwrap().unwrap();
    assert!((station - 2461446.2334424853).abs() * 86400. < 60.);
    assert!(!calc_ut(station - 0.01, Planet::Mercury, true)
        .unwrap()
        .is_retrograde());
    assert!(calc_ut(station + 0.01, Planet::Mercury, true)
        .unwrap()
        .is_retrograde());
    assert_eq!(next_station(JAN, Planet::Mercury, 30.).unwrap(), None);
    let ingress = next_ingress(JAN, Planet::Moon, 2.).unwrap().unwrap();
    assert!((ingress - 2461406.92770023).abs() * 86400. < 30.);
    let square = next_aspect(JAN, Planet::Moon, Planet::Mercury, 90., 30.)
        .unwrap()
        .unwrap();
    assert!((square - 2461422.11578004).abs() * 86400. < 30.);
    assert!(next_ingress(JAN, Planet::Sun, f64::INFINITY).is_err());
}

#[test]
fn void_of_course_ends_at_ingress() {
    assert!(!is_void_of_course_moon(JAN).unwrap());
    assert!(is_void_of_course_moon(JAN + 9. / 24.).unwrap());
    assert!(!is_void_of_course_moon(JAN + 10.3 / 24.).unwrap());
}

#[test]
fn applying_is_symmetric_and_handles_retrograde() {
    let mut pair = get_all_planetary_positions(JAN).unwrap();
    pair.truncate(2);
    pair[0].longitude = 359.;
    pair[0].speed = 2.;
    pair[1].longitude = 1.;
    pair[1].speed = 1.;
    for _ in 0..2 {
        let result = compute_aspects(&pair, &pair);
        assert_eq!(result.len(), 1);
        assert!(result[0].is_applying);
        pair.reverse();
    }
    pair[0].speed = -1.;
    assert!(!compute_aspects(&pair, &pair)[0].is_applying);
    pair[0].longitude = 91.;
    pair[1].longitude = 0.;
    let fixed = pair[1..].to_vec();
    assert!(compute_aspects(&pair[..1], &fixed)[0].is_applying);
    assert_eq!(compute_aspects(&pair, &pair.clone()).len(), 4);
}

#[test]
fn unequal_hours_change_at_vilnius_sunrise() {
    // Friday, Vilnius. Swiss rise 06:41 UT, set 14:03 UT.
    let ruler = |h| planetary_hour_at(JAN + h / 24., 54.69, 25.28).unwrap();
    assert_eq!(ruler(6.6), "sun");
    assert_eq!(ruler(6.8), "venus");
    assert_eq!(ruler(7.4), "mercury");
    assert!(planetary_hour_at(JAN, 80., 0.).is_err());
}

#[test]
fn invalid_inputs_are_not_valid_charts() {
    assert!(calc_houses(JAN + 8. / 24., 69.65, 18.96).is_err());
    assert!(calc_houses(JAN, 0., f64::NAN).is_err());
    assert!(calc_ut(f64::NAN, Planet::Moon, true).is_err());
    assert!(is_eclipse(julday_greg(2101, 1, 1, 0.)).is_err());
    assert_eq!(get_planet_in_house(90., &[]), 0);
    let houses = get_natal_chart(JAN, 54.69, 25.28).unwrap().houses;
    for h in &houses {
        assert_eq!(
            get_planet_in_house(h.cusp_longitude, &houses),
            h.house_number
        );
    }
}

#[test]
fn delta_t_and_speed_regressions() {
    let jd = julday_greg(1950, 1, 1, 0.);
    for t in [jd - 0.01, jd, jd + 0.01] {
        assert!((delta_t(t) * 86400. - 28.93).abs() < 0.5);
    }
    let mercury = calc_ut(julday_greg(2031, 3, 26, 0.), Planet::Mercury, true).unwrap();
    assert!(mercury.speed_longitude > 0.);
    assert_ne!(mercury.speed_latitude, 0.);
    assert_ne!(mercury.speed_distance, 0.);
    for year in [1899, 1900, 2100, 2101] {
        for &body in Planet::all() {
            let p = calc_ut(julday_greg(year, 12, 31, 23.999), body, true).unwrap();
            assert!(p.longitude.is_finite() && p.speed_longitude.is_finite());
        }
    }
}
