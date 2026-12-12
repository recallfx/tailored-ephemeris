//! JPL DE440s compressed by scripts/positions.py. Each row is three
//! signed little-endian Chebyshev coefficients for heliocentric XYZ.
use crate::{Error, Planet, Result};

pub(crate) const START: f64 = 2415020.5;
pub(crate) const END: f64 = 2488434.5;

pub(crate) fn xyz(jd: f64, planet: Planet) -> Result<[f64; 3]> {
    let (bytes, days, degree, scale): (&[u8], f64, usize, f64) = match planet {
        Planet::Mercury => (include_bytes!("data/1.bin"), 26., 16, 2e9),
        Planet::Venus => (include_bytes!("data/2.bin"), 96., 13, 2e9),
        Planet::Earth => (include_bytes!("data/3.bin"), 104., 13, 2e9),
        Planet::Mars => (include_bytes!("data/4.bin"), 160., 14, 1e9),
        Planet::Jupiter => (include_bytes!("data/5.bin"), 600., 12, 3e8),
        Planet::Saturn => (include_bytes!("data/6.bin"), 800., 12, 2e8),
        Planet::Uranus => (include_bytes!("data/7.bin"), 1200., 12, 1e8),
        Planet::Neptune => (include_bytes!("data/8.bin"), 1600., 12, 6e7),
        Planet::Pluto => (include_bytes!("data/9.bin"), 1600., 12, 4e7),
        _ => return Err(Error::InvalidPlanet(planet as i32)),
    };
    let t = (jd - (START - 2.)) / days;
    let x = 2. * t.fract() - 1.;
    let size = (degree + 1) * 12;
    let offset = t as usize * size;
    let mut xyz = [0.; 3];
    let (mut prev, mut term) = (x, 1.);
    for row in bytes[offset..offset + size].chunks_exact(12) {
        for (sum, chunk) in xyz.iter_mut().zip(row.chunks_exact(4)) {
            *sum += term * i32::from_le_bytes(chunk.try_into().unwrap()) as f64;
        }
        // T0 = 1, T1 = x, Tn+1 = 2x Tn - Tn-1
        (prev, term) = (term, 2. * x * term - prev);
    }
    Ok(xyz.map(|c| c / scale))
}
