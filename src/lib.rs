//! Horoscope - Minimal astronomical calculations for horoscope generation
//!
//! This library provides calculations for:
//! - Planet positions (Sun, Moon, Mercury through Pluto)
//! - True lunar node
//! - House cusps (Placidus system)
//!
//! Uses embedded DE440s fits for modern planets and a lunar periodic series.
//! Licensed under GPL-3.0.

#![allow(clippy::excessive_precision)]

pub mod astrology;
pub mod constants;
mod de440;
pub mod events;
pub mod houses;
pub mod julian;
pub mod math;
pub mod moon;
pub mod nodes;
pub mod planets;

#[cfg(feature = "wasm")]
pub mod wasm;

pub use constants::*;
pub use julian::*;
pub use math::deg_norm;

/// Planet identifiers (matching Swiss Ephemeris)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum Planet {
    Sun = 0,
    Moon = 1,
    Mercury = 2,
    Venus = 3,
    Mars = 4,
    Jupiter = 5,
    Saturn = 6,
    Uranus = 7,
    Neptune = 8,
    Pluto = 9,
    MeanNode = 10,
    TrueNode = 11,
    Earth = 14,
}

impl Planet {
    pub fn from_i32(id: i32) -> Option<Self> {
        match id {
            0 => Some(Planet::Sun),
            1 => Some(Planet::Moon),
            2 => Some(Planet::Mercury),
            3 => Some(Planet::Venus),
            4 => Some(Planet::Mars),
            5 => Some(Planet::Jupiter),
            6 => Some(Planet::Saturn),
            7 => Some(Planet::Uranus),
            8 => Some(Planet::Neptune),
            9 => Some(Planet::Pluto),
            10 => Some(Planet::MeanNode),
            11 => Some(Planet::TrueNode),
            14 => Some(Planet::Earth),
            _ => None,
        }
    }

    pub fn all() -> &'static [Planet] {
        &[
            Planet::Sun,
            Planet::Moon,
            Planet::Mercury,
            Planet::Venus,
            Planet::Mars,
            Planet::Jupiter,
            Planet::Saturn,
            Planet::Uranus,
            Planet::Neptune,
            Planet::Pluto,
            Planet::TrueNode,
        ]
    }

    /// Planets valid for heliocentric calculations (Earth + Mercury through Pluto)
    pub fn heliocentric_planets() -> &'static [Planet] {
        &[
            Planet::Earth,
            Planet::Mercury,
            Planet::Venus,
            Planet::Mars,
            Planet::Jupiter,
            Planet::Saturn,
            Planet::Uranus,
            Planet::Neptune,
            Planet::Pluto,
        ]
    }
}

/// Position result with longitude, latitude, distance, and speeds
#[derive(Debug, Clone, Copy, Default)]
pub struct Position {
    /// Ecliptic longitude in degrees (0-360)
    pub longitude: f64,
    /// Ecliptic latitude in degrees
    pub latitude: f64,
    /// Distance in AU
    pub distance: f64,
    /// Speed in longitude (degrees/day)
    pub speed_longitude: f64,
    /// Speed in latitude (degrees/day)
    pub speed_latitude: f64,
    /// Speed in distance (AU/day)
    pub speed_distance: f64,
}

impl Position {
    /// Get zodiac sign index (0 = Aries, 11 = Pisces)
    pub fn sign(&self) -> u8 {
        ((self.longitude / 30.0) as u8) % 12
    }

    /// Get degree within sign (0-30)
    pub fn sign_degree(&self) -> f64 {
        self.longitude % 30.0
    }

    /// Is the planet retrograde?
    pub fn is_retrograde(&self) -> bool {
        self.speed_longitude < 0.0
    }
}

/// House cusps result
#[derive(Debug, Clone, Default)]
pub struct Houses {
    /// House cusps in degrees (index 1-12, index 0 unused)
    pub cusps: [f64; 13],
    /// Ascendant in degrees
    pub ascendant: f64,
    /// Midheaven (MC) in degrees
    pub mc: f64,
    /// ARMC (sidereal time * 15)
    pub armc: f64,
    /// Vertex
    pub vertex: f64,
}

/// Error type
#[derive(Debug, Clone)]
pub enum Error {
    InvalidDate,
    InvalidPlanet(i32),
    CalculationError(String),
    OutOfRange,
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Error::InvalidDate => write!(f, "Invalid date"),
            Error::InvalidPlanet(id) => write!(f, "Invalid planet: {}", id),
            Error::CalculationError(msg) => write!(f, "Calculation error: {}", msg),
            Error::OutOfRange => write!(f, "Date out of range"),
        }
    }
}

impl std::error::Error for Error {}

pub type Result<T> = std::result::Result<T, Error>;

/// Calculate planet position
///
/// # Arguments
/// * `jd_ut` - Julian day (Universal Time)
/// * `planet` - Planet identifier
/// * `speed` - Whether to calculate speed
///
/// # Returns
/// Position with longitude, latitude, distance, and optionally speeds
pub fn calc_ut(jd_ut: f64, planet: Planet, speed: bool) -> Result<Position> {
    // Convert UT to ET (add delta-T)
    validate_jd(jd_ut)?;
    let jd_et = jd_ut + delta_t(jd_ut);

    match planet {
        Planet::Moon => moon::calc_moon(jd_et, speed),
        Planet::MeanNode => with_speed(jd_et, speed, |t| {
            Ok(Position {
                longitude: deg_norm(nodes::calc_mean_node(t) + math::nutation(t).0),
                ..Position::default()
            })
        }),
        Planet::TrueNode => nodes::calc_true_node(jd_et, speed),
        _ => planets::calc_planet(jd_et, planet, speed),
    }
}

/// Calculate heliocentric planet position
///
/// # Arguments
/// * `jd_ut` - Julian day (Universal Time)
/// * `planet` - Planet identifier (Earth, Mercury through Pluto; not Sun/Moon/TrueNode)
/// * `speed` - Whether to calculate speed
///
/// # Returns
/// Position with heliocentric ecliptic longitude, latitude, distance from Sun, and optionally speed.
/// Speed is always positive (no retrograde in heliocentric frame).
pub fn calc_heliocentric_ut(jd_ut: f64, planet: Planet, speed: bool) -> Result<Position> {
    validate_jd(jd_ut)?;
    let jd_et = jd_ut + delta_t(jd_ut);
    planets::calc_heliocentric(jd_et, planet, speed)
}

/// Calculate house cusps (Placidus system)
///
/// # Arguments
/// * `jd_ut` - Julian day (Universal Time)
/// * `lat` - Geographic latitude in degrees
/// * `lon` - Geographic longitude in degrees
///
/// # Returns
/// House cusps and angles
pub fn calc_houses(jd_ut: f64, lat: f64, lon: f64) -> Result<Houses> {
    houses::calc_houses_placidus(jd_ut, lat, lon)
}

/// TT minus UT in days. Espenak & Meeus polynomials for historical epochs
/// (https://eclipse.gsfc.nasa.gov/SEhelp/deltatpoly2004.html).
/// Modern values interpolate rounded Swiss Ephemeris 2.10.03 samples.
/// Future values are model estimates, not measured Earth rotation.
pub fn delta_t(jd: f64) -> f64 {
    fn poly(x: f64, c: &[f64]) -> f64 {
        c.iter().rev().fold(0., |v, a| v * x + a)
    }
    let y = jd_to_year(jd);
    let long_term = -20. + 32. * ((y - 1820.) / 100.).powi(2);
    let seconds = if y < -500. {
        long_term
    } else if y < 500. {
        poly(
            y / 100.,
            &[
                10583.6,
                -1014.41,
                33.78311,
                -5.952053,
                -0.1798452,
                0.022174192,
                0.0090316521,
            ],
        )
    } else if y < 1600. {
        poly(
            (y - 1000.) / 100.,
            &[
                1574.2,
                -556.01,
                71.23472,
                0.319781,
                -0.8503463,
                -0.005050998,
                0.0083572073,
            ],
        )
    } else if y < 1700. {
        poly(y - 1600., &[120., -0.9808, -0.01532, 1. / 7129.])
    } else if y < 1800. {
        poly(
            y - 1700.,
            &[8.83, 0.1603, -0.0059285, 0.00013336, -1. / 1174000.],
        )
    } else if y < 1860. {
        poly(
            y - 1800.,
            &[
                13.72,
                -0.332447,
                0.0068612,
                0.0041116,
                -0.00037436,
                0.0000121272,
                -0.0000001699,
                0.000000000875,
            ],
        )
    } else if y < 1900. {
        poly(
            y - 1860.,
            &[
                7.62,
                0.5737,
                -0.251754,
                0.01680668,
                -0.0004473624,
                1. / 233174.,
            ],
        )
    } else if y < 1920. {
        poly(
            y - 1900.,
            &[-2.79, 1.494119, -0.0598939, 0.0061966, -0.000197],
        )
    } else if y < 1941. {
        poly(y - 1920., &[21.20, 0.84493, -0.0761, 0.0020936])
    } else if y < 1961. {
        poly(y - 1950., &[29.07, 0.407, -1. / 233., 1. / 2547.])
    } else if y < 1986. {
        poly(y - 1975., &[45.45, 1.067, -1. / 260., -1. / 718.])
    } else if y < 2005. {
        poly(
            y - 2000.,
            &[
                63.86,
                0.3345,
                -0.060374,
                0.0017275,
                0.000651814,
                0.00002373599,
            ],
        )
    } else if y < 2100. {
        const SAMPLES: [f64; 20] = [
            64.69, 66.07, 67.64, 69.36, 69., 69.28, 70.51, 71.80, 73.16, 74.58, 76.08, 77.64,
            79.29, 81.01, 82.81, 84.71, 86.69, 88.76, 90.92, 93.18,
        ];
        let t = (y - 2005.) / 5.;
        let i = t as usize;
        SAMPLES[i] + t.fract() * (SAMPLES[i + 1] - SAMPLES[i])
    } else if y < 2150. {
        long_term - (2150. - y) * (230.88 - 93.18) / 50.
    } else {
        long_term
    };
    seconds / 86400.
}

pub(crate) fn validate_jd(jd: f64) -> Result<()> {
    if !jd.is_finite() {
        return Err(Error::InvalidDate);
    }
    if !(MOSHIER_START..=MOSHIER_END).contains(&jd) {
        return Err(Error::OutOfRange);
    }
    Ok(())
}

/// Use the same position model on both sides, including across 0°.
pub(crate) fn with_speed(
    jd: f64,
    speed: bool,
    position: impl Fn(f64) -> Result<Position>,
) -> Result<Position> {
    validate_jd(jd)?;
    let mut p = position(jd)?;
    if speed {
        const DT: f64 = 0.005;
        let before = position(jd - DT)?;
        let after = position(jd + DT)?;
        p.speed_longitude = math::angle_diff(after.longitude, before.longitude) / (2. * DT);
        p.speed_latitude = (after.latitude - before.latitude) / (2. * DT);
        p.speed_distance = (after.distance - before.distance) / (2. * DT);
    }
    Ok(p)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_planet_enum() {
        assert_eq!(Planet::Sun as i32, 0);
        assert_eq!(Planet::Moon as i32, 1);
        assert_eq!(Planet::TrueNode as i32, 11);

        assert_eq!(Planet::from_i32(0), Some(Planet::Sun));
        assert_eq!(Planet::from_i32(99), None);
    }

    #[test]
    fn test_position_sign() {
        let pos = Position {
            longitude: 45.0,
            ..Default::default()
        };
        assert_eq!(pos.sign(), 1); // Taurus
        assert!((pos.sign_degree() - 15.0).abs() < 0.001);
    }

    #[test]
    fn test_delta_t() {
        // Delta-T around 2000 should be about 63-64 seconds
        let dt = delta_t(J2000);
        assert!((dt * 86400.0 - 63.8).abs() < 1.0);
    }
}
