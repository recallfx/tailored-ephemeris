// Regenerate with uv run scripts/verify.py --fixtures (Swiss Ephemeris, Moshier).
use tailored_ephemeris::{calc_ut, math::angle_diff, Planet};

#[test]
fn apparent_positions_and_daily_motion() {
    for line in include_str!("reference.csv").lines().skip(1) {
        let v: Vec<f64> = line.split(',').map(|x| x.parse().unwrap()).collect();
        let body = Planet::from_i32(v[1] as i32).unwrap();
        let p = calc_ut(v[0], body, true).unwrap();
        let error = angle_diff(p.longitude, v[2]).abs() * 3600.;
        assert!(
            error < if body == Planet::Moon { 25. } else { 5. },
            "{line}: {error} arcsec"
        );
        assert!((p.latitude - v[3]).abs() < 0.005, "{line}: {p:?}");
        assert!(
            (p.distance - v[4]).abs() < 0.00001 * v[4].max(1.),
            "{line}: {p:?}"
        );
        assert!((p.speed_longitude - v[5]).abs() < 0.002, "{line}: {p:?}");
        assert_eq!(p.is_retrograde(), v[5] < 0., "{line}");
        assert_eq!(p.sign(), (v[2] / 30.) as u8, "{line}");
    }
}
