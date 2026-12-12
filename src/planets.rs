//! Apparent geocentric and geometric heliocentric coordinates of date.
use crate::constants::*;
use crate::math::*;
use crate::{de440, with_speed, Error, Planet, Position, Result};

fn spherical(jd: f64, xyz: [f64; 3]) -> Position {
    let [lon, lat, distance] = cart_to_pol(&xyz);
    Position {
        longitude: deg_norm(lon.to_degrees() + nutation(jd).0),
        latitude: lat.to_degrees(),
        distance,
        ..Position::default()
    }
}

fn heliocentric(jd: f64, body: Planet, modern: bool) -> Result<[f64; 3]> {
    if !modern {
        return kepler(jd, body);
    }
    let mut xyz = de440::xyz(jd, body)?;
    if body == Planet::Earth {
        let moon = crate::moon::geometric(jd);
        let offset = pol_to_cart(&[
            moon.longitude.to_radians(),
            moon.latitude.to_radians(),
            moon.distance / (1. + EARTH_MOON_MRAT),
        ]);
        for i in 0..3 {
            xyz[i] -= offset[i];
        }
    }
    Ok(xyz)
}

pub fn calc_heliocentric(jd_et: f64, planet: Planet, calc_speed: bool) -> Result<Position> {
    let modern = (de440::START..de440::END).contains(&jd_et);
    with_speed(jd_et, calc_speed, |jd| {
        Ok(spherical(jd, heliocentric(jd, planet, modern)?))
    })
}

pub fn calc_planet(jd_et: f64, planet: Planet, calc_speed: bool) -> Result<Position> {
    if planet != Planet::Sun
        && (!Planet::heliocentric_planets().contains(&planet) || planet == Planet::Earth)
    {
        return Err(Error::InvalidPlanet(planet as i32));
    }
    let modern = (de440::START..de440::END).contains(&jd_et);
    with_speed(jd_et, calc_speed, |jd| {
        let earth = heliocentric(jd, Planet::Earth, modern)?;
        let mut ray = earth.map(|x| -x);
        if planet != Planet::Sun {
            let mut delay = 0.;
            for _ in 0..3 {
                let target = heliocentric(jd - delay, planet, modern)?;
                for i in 0..3 {
                    ray[i] = target[i] - earth[i];
                }
                delay = norm(ray) * LIGHTTIME_AUNIT;
            }
        }
        // First-order annual aberration. Remove the component along the
        // sightline so the correction leaves the distance unchanged.
        let r = norm(ray);
        let before = heliocentric(jd - 0.01, Planet::Earth, modern)?;
        let after = heliocentric(jd + 0.01, Planet::Earth, modern)?;
        let beta: [f64; 3] = std::array::from_fn(|i| (after[i] - before[i]) / (0.02 * CLIGHT));
        let radial = ray.iter().zip(beta).map(|(x, v)| x * v).sum::<f64>() / r;
        for i in 0..3 {
            ray[i] += r * beta[i] - radial * ray[i];
        }
        Ok(spherical(jd, ray))
    })
}

fn norm([x, y, z]: [f64; 3]) -> f64 {
    (x * x + y * y + z * z).sqrt()
}

// Lower precision fallback outside 1900–2100.
fn kepler(jd: f64, planet: Planet) -> Result<[f64; 3]> {
    if planet == Planet::Earth {
        let (x, y, z) = calc_earth_helio(jd);
        return Ok([x, y, z]);
    }
    let (mean_lon, semi_major, ecc, incl, asc_node, lon_peri) =
        get_orbital_elements(jd, planet).ok_or(Error::InvalidPlanet(planet as i32))?;
    // Mean anomaly
    let m = deg_norm(mean_lon - lon_peri) * DEG_TO_RAD;

    // Solve Kepler's equation: E - e*sin(E) = M
    let e_anom = solve_kepler(m, ecc);

    // True anomaly
    let v = 2.0 * ((1.0 + ecc).sqrt() * (e_anom / 2.0).tan()).atan2((1.0 - ecc).sqrt());

    // Heliocentric distance
    let r = semi_major * (1.0 - ecc * e_anom.cos());

    // Argument of latitude
    let u = v + (lon_peri - asc_node) * DEG_TO_RAD;

    // Convert to heliocentric ecliptic coordinates
    let incl_rad = incl * DEG_TO_RAD;
    let node_rad = asc_node * DEG_TO_RAD;

    let x_ecl = r * (node_rad.cos() * u.cos() - node_rad.sin() * u.sin() * incl_rad.cos());
    let y_ecl = r * (node_rad.sin() * u.cos() + node_rad.cos() * u.sin() * incl_rad.cos());
    let z_ecl = r * u.sin() * incl_rad.sin();

    Ok([x_ecl, y_ecl, z_ecl])
}

/// Get orbital elements for a planet at a given Julian date
fn get_orbital_elements(jd: f64, planet: Planet) -> Option<(f64, f64, f64, f64, f64, f64)> {
    let t = (jd - J2000) / DAYS_PER_CENTURY;

    match planet {
        Planet::Mercury => {
            let l = deg_norm(252.2509 + 149474.0722 * t);
            let a = 0.38710;
            let e = 0.20563 + 0.000020 * t;
            let i = 7.005 + 0.0018 * t;
            let omega = 48.331 + 1.1852 * t;
            let pi = 77.456 + 1.5555 * t;
            Some((l, a, e, i, omega, pi))
        }
        Planet::Venus => {
            let l = deg_norm(181.9798 + 58519.2130 * t);
            let a = 0.72333;
            let e = 0.00677 - 0.000047 * t;
            let i = 3.3947 + 0.0010 * t;
            let omega = 76.680 + 0.9011 * t;
            let pi = 131.533 + 1.4087 * t;
            Some((l, a, e, i, omega, pi))
        }
        Planet::Mars => {
            let l = deg_norm(355.4330 + 19141.6964 * t);
            let a = 1.52368;
            let e = 0.09340 + 0.000090 * t;
            let i = 1.8497 - 0.0007 * t;
            let omega = 49.558 + 0.7721 * t;
            let pi = 336.060 + 1.8410 * t;
            Some((l, a, e, i, omega, pi))
        }
        Planet::Jupiter => {
            let l = deg_norm(34.29644051 + 3036.06 * t + 0.00022374 * t * t);
            let a = 5.202887 + 0.0000019 * t;
            let e = 0.04838624 - 0.00013253 * t;
            let i = 1.30327 - 0.00019872 * t;
            let omega = 100.47390909 + 0.20469106 * t;
            let pi = 14.72847983 + 0.21252668 * t;
            Some((l, a, e, i, omega, pi))
        }
        Planet::Saturn => {
            let l = deg_norm(50.11432077 + 1223.88 * t - 0.00019837 * t * t);
            let a = 9.536676 + 0.0000044 * t;
            let e = 0.05386179 - 0.00050991 * t;
            let i = 2.48887878 + 0.00193609 * t;
            let omega = 113.66242448 - 0.28867794 * t;
            let pi = 92.59887831 - 0.04149890 * t;
            Some((l, a, e, i, omega, pi))
        }
        Planet::Uranus => {
            let l = deg_norm(313.24710451 + 429.8520 * t + 0.00000434 * t * t);
            let a = 19.189165 - 0.0000024 * t;
            let e = 0.04725744 - 0.00004397 * t;
            let i = 0.77319689 - 0.00019490 * t;
            let omega = 74.01692503 + 0.04240589 * t;
            let pi = 170.95427630 + 0.40805281 * t;
            Some((l, a, e, i, omega, pi))
        }
        Planet::Neptune => {
            let l = deg_norm(304.88197031 + 219.8995 * t - 0.00000070 * t * t);
            let a = 30.069923 + 0.00000026 * t;
            let e = 0.00859048 + 0.00000513 * t;
            let i = 1.76995259 + 0.00022400 * t;
            let omega = 131.78422574 - 0.00508664 * t;
            let pi = 44.96476227 - 0.32241464 * t;
            Some((l, a, e, i, omega, pi))
        }
        Planet::Pluto => {
            let l = deg_norm(238.9286 + 146.60 * t);
            let a = 39.48169;
            let e = 0.24883 + 0.00005 * t;
            let i = 17.1417;
            let omega = 110.299;
            let pi = 224.067;
            Some((l, a, e, i, omega, pi))
        }
        _ => None,
    }
}

/// Calculate Earth's heliocentric position
fn calc_earth_helio(jd: f64) -> (f64, f64, f64) {
    let t = (jd - J2000) / DAYS_PER_CENTURY;

    // Earth mean elements
    let l = deg_norm(100.4665 + 36000.7698 * t) * DEG_TO_RAD;
    let e = 0.01671 - 0.00004 * t;

    // Mean anomaly
    let m = deg_norm(357.5291 + 35999.0503 * t) * DEG_TO_RAD;

    // Equation of center
    let c = (2.0 * e - 0.25 * e * e * e) * m.sin()
        + 1.25 * e * e * (2.0 * m).sin()
        + 13.0 / 12.0 * e * e * e * (3.0 * m).sin();

    // True longitude and radius
    let v = l + c;
    let r = 1.00014 * (1.0 - e * e) / (1.0 + e * (m + c).cos());

    (r * v.cos(), r * v.sin(), 0.0)
}

/// Solve Kepler's equation iteratively
fn solve_kepler(m: f64, e: f64) -> f64 {
    let mut ea = m;
    for _ in 0..10 {
        let delta = (ea - e * ea.sin() - m) / (1.0 - e * ea.cos());
        ea -= delta;
        if delta.abs() < 1e-12 {
            break;
        }
    }
    ea
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::julian::julday_greg;

    #[test]
    fn test_sun_position() {
        // Test Sun position at J2000
        let pos = calc_planet(J2000, Planet::Sun, true).unwrap();
        // Sun should be around 280° longitude at J2000
        assert!((pos.longitude - 280.5).abs() < 1.0);
        assert!(pos.latitude.abs() < 0.1);
    }

    #[test]
    fn test_mercury_position() {
        let jd = julday_greg(2024, 1, 1, 12.0);
        let pos = calc_planet(jd, Planet::Mercury, true).unwrap();
        // Just check it returns a valid position
        assert!(pos.longitude >= 0.0 && pos.longitude < 360.0);
        assert!(pos.distance > 0.0);
    }

    #[test]
    fn test_heliocentric_earth_opposite_sun() {
        // Earth's heliocentric longitude should be ~180° opposite to geocentric Sun longitude
        let jd = julday_greg(2024, 1, 1, 12.0);
        let sun_geo = calc_planet(jd, Planet::Sun, true).unwrap();
        let earth_helio = calc_heliocentric(jd, Planet::Earth, true).unwrap();

        let diff = ((earth_helio.longitude - sun_geo.longitude).abs() - 180.0).abs();
        assert!(
            diff < 1.0,
            "Earth heliocentric should be ~180° from geocentric Sun, diff from 180°: {:.4}°",
            diff
        );
    }

    #[test]
    fn test_heliocentric_earth_distance() {
        // Earth distance from Sun should be ~1 AU (0.983 - 1.017 range)
        let jd = julday_greg(2024, 6, 15, 12.0);
        let earth = calc_heliocentric(jd, Planet::Earth, false).unwrap();
        assert!(
            earth.distance > 0.983 && earth.distance < 1.017,
            "Earth distance should be ~1 AU, got {:.6}",
            earth.distance
        );
    }

    #[test]
    fn test_heliocentric_mercury_distance() {
        // Mercury distance ~0.3-0.47 AU
        let jd = julday_greg(2024, 1, 1, 12.0);
        let pos = calc_heliocentric(jd, Planet::Mercury, false).unwrap();
        assert!(
            pos.distance > 0.3 && pos.distance < 0.47,
            "Mercury helio distance should be 0.3-0.47 AU, got {:.6}",
            pos.distance
        );
    }

    #[test]
    fn test_heliocentric_jupiter_distance() {
        // Jupiter distance ~4.9-5.5 AU
        let jd = julday_greg(2024, 1, 1, 12.0);
        let pos = calc_heliocentric(jd, Planet::Jupiter, false).unwrap();
        assert!(
            pos.distance > 4.9 && pos.distance < 5.5,
            "Jupiter helio distance should be 4.9-5.5 AU, got {:.6}",
            pos.distance
        );
    }

    #[test]
    fn test_heliocentric_speeds_positive() {
        // All heliocentric speeds should be positive (no retrograde)
        let jd = julday_greg(2024, 1, 1, 12.0);
        for &planet in Planet::heliocentric_planets() {
            let pos = crate::calc_heliocentric_ut(
                jd - crate::delta_t(jd), // convert back since calc_heliocentric_ut adds delta_t
                planet,
                true,
            )
            .unwrap();
            assert!(
                pos.speed_longitude > 0.0,
                "{:?} heliocentric speed should be positive, got {:.6}",
                planet,
                pos.speed_longitude
            );
        }
    }

    #[test]
    fn test_heliocentric_inner_faster_than_outer() {
        // Inner planets should have faster heliocentric speed than outer planets
        let jd = julday_greg(2024, 1, 1, 12.0);
        let mercury = calc_heliocentric(jd, Planet::Mercury, true).unwrap();
        let venus = calc_heliocentric(jd, Planet::Venus, true).unwrap();
        let earth = calc_heliocentric(jd, Planet::Earth, true).unwrap();
        let mars = calc_heliocentric(jd, Planet::Mars, true).unwrap();
        let jupiter = calc_heliocentric(jd, Planet::Jupiter, true).unwrap();
        let saturn = calc_heliocentric(jd, Planet::Saturn, true).unwrap();
        let neptune = calc_heliocentric(jd, Planet::Neptune, true).unwrap();

        assert!(
            mercury.speed_longitude > venus.speed_longitude,
            "Mercury should be faster than Venus"
        );
        assert!(
            venus.speed_longitude > earth.speed_longitude,
            "Venus should be faster than Earth"
        );
        assert!(
            earth.speed_longitude > mars.speed_longitude,
            "Earth should be faster than Mars"
        );
        assert!(
            mars.speed_longitude > jupiter.speed_longitude,
            "Mars should be faster than Jupiter"
        );
        assert!(
            jupiter.speed_longitude > saturn.speed_longitude,
            "Jupiter should be faster than Saturn"
        );
        assert!(
            saturn.speed_longitude > neptune.speed_longitude,
            "Saturn should be faster than Neptune"
        );
    }

    #[test]
    fn test_heliocentric_valid_longitudes() {
        // All heliocentric longitudes should be in 0-360 range
        let jd = julday_greg(2024, 1, 1, 12.0);
        for &planet in &[
            Planet::Mercury,
            Planet::Venus,
            Planet::Mars,
            Planet::Jupiter,
            Planet::Saturn,
            Planet::Uranus,
            Planet::Neptune,
            Planet::Pluto,
        ] {
            let pos = calc_heliocentric(jd, planet, false).unwrap();
            assert!(
                pos.longitude >= 0.0 && pos.longitude < 360.0,
                "{:?} helio longitude out of range: {:.4}",
                planet,
                pos.longitude
            );
        }
        let earth = calc_heliocentric(jd, Planet::Earth, false).unwrap();
        assert!(
            earth.longitude >= 0.0 && earth.longitude < 360.0,
            "Earth helio longitude out of range: {:.4}",
            earth.longitude
        );
    }

    #[test]
    fn test_kepler_solver() {
        // Test Kepler solver with known values
        let m = 0.5; // Mean anomaly
        let e = 0.1; // Eccentricity
        let ea = solve_kepler(m, e);
        // Check the solution satisfies Kepler's equation
        let check = ea - e * ea.sin();
        assert!((check - m).abs() < 1e-10);
    }
}
