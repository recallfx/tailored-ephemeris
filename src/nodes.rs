//! Lunar node calculations
//!
//! Calculates the True (osculating) North Node of the Moon.

use crate::constants::*;
use crate::math::*;
use crate::{Position, Result};

/// Calculate True Lunar Node position
pub fn calc_true_node(jd_et: f64, calc_speed: bool) -> Result<Position> {
    crate::with_speed(jd_et, calc_speed, |jd| {
        // The ascending node points along z × (r × v). The central
        // difference scale cancels when taking the direction.
        let xyz = |t| {
            let p = crate::moon::geometric(t);
            pol_to_cart(&[
                p.longitude.to_radians(),
                p.latitude.to_radians(),
                p.distance,
            ])
        };
        let [x, y, z] = xyz(jd);
        let a = xyz(jd - 0.005);
        let b = xyz(jd + 0.005);
        let [dx, dy, dz] = std::array::from_fn(|i| b[i] - a[i]);
        let node = (y * dz - z * dy).atan2(x * dz - z * dx);
        Ok(Position {
            longitude: deg_norm(node.to_degrees() + nutation(jd).0),
            ..Position::default()
        })
    })
}

/// Calculate Mean Lunar Node position
pub fn calc_mean_node(jd_et: f64) -> f64 {
    let t = (jd_et - J2000) / DAYS_PER_CENTURY;

    deg_norm(125.0445479 - 1934.1362891 * t + 0.0020754 * t * t + t * t * t / 467441.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::julian::julday_greg;

    #[test]
    fn test_true_node() {
        let jd = julday_greg(2024, 1, 1, 12.0);
        let pos = calc_true_node(jd, true).unwrap();

        // Node should be between 0 and 360
        assert!(pos.longitude >= 0.0 && pos.longitude < 360.0);

        // Node moves retrograde (negative speed)
        assert!(pos.speed_longitude < 0.0);
    }

    #[test]
    fn test_mean_node() {
        // At J2000, mean node should be around 125°
        let node = calc_mean_node(J2000);
        assert!((node - 125.0).abs() < 1.0);
    }
}
