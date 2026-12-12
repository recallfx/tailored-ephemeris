//! Searches use UT Julian days. A returned time is the first crossing after
//! the start. Bracket to a fraction of a second, independent of model error.
use crate::{astrology, calc_ut, delta_t, math::*, Error, Planet, Result};

fn bisect(mut lo: f64, mut hi: f64, mut left: f64, f: &impl Fn(f64) -> Result<f64>) -> Result<f64> {
    while hi - lo > 1e-7 {
        let mid = (lo + hi) * 0.5;
        let y = f(mid)?;
        if y == 0. {
            return Ok(mid);
        }
        if left.signum() == y.signum() {
            lo = mid;
            left = y;
        } else {
            hi = mid;
        }
    }
    Ok(hi)
}

fn crossing(
    jd: f64,
    days: f64,
    step: f64,
    period: f64,
    f: impl Fn(f64) -> Result<f64>,
) -> Result<Option<f64>> {
    crate::validate_jd(jd)?;
    if !(0.0..=3660.).contains(&days) {
        return Err(Error::OutOfRange);
    }
    let end = jd + days;
    let mut t = jd;
    let mut a = f(t)?;
    while t < end {
        let next = (t + step).min(end);
        let b = f(next)?;
        // Ignore the jump opposite the target in a wrapped angle.
        if b == 0. {
            return Ok(Some(next));
        }
        if a * b < 0. && (b - a).abs() < period / 2. {
            return bisect(t, next, a, &f).map(Some);
        }
        t = next;
        a = b;
    }
    Ok(None)
}

fn lon(jd: f64, p: Planet) -> Result<f64> {
    Ok(calc_ut(jd, p, false)?.longitude)
}

/// Next change of zodiac sign in either direction within the search horizon.
pub fn next_ingress(jd: f64, planet: Planet, days: f64) -> Result<Option<f64>> {
    crossing(jd, days, 0.25, 30., |t| {
        Ok((lon(t, planet)? + 15.).rem_euclid(30.) - 15.)
    })
}

/// Next reversal of apparent longitude speed for Mercury through Pluto.
pub fn next_station(jd: f64, planet: Planet, days: f64) -> Result<Option<f64>> {
    if !(2..=9).contains(&(planet as i32)) {
        return Err(Error::InvalidPlanet(planet as i32));
    }
    crossing(jd, days, 1., f64::INFINITY, |t| {
        Ok(calc_ut(t, planet, true)?.speed_longitude)
    })
}

/// Next directed lunar elongation in degrees (0 new, 90 first quarter,
/// 180 full, 270 last quarter).
pub fn next_moon_phase(jd: f64, angle: f64) -> Result<f64> {
    if !(0.0..360.).contains(&angle) {
        return Err(Error::CalculationError("invalid phase angle".into()));
    }
    crossing(jd, 32., 1., 360., |t| {
        Ok(angle_diff(
            lon(t, Planet::Moon)? - lon(t, Planet::Sun)?,
            angle,
        ))
    })?
    .ok_or_else(|| Error::CalculationError("lunar phase not bracketed".into()))
}

/// Next exact angular separation (0–180 degrees), either orientation.
pub fn next_aspect(
    jd: f64,
    first: Planet,
    second: Planet,
    angle: f64,
    days: f64,
) -> Result<Option<f64>> {
    if first == second || !(0.0..=180.).contains(&angle) {
        return Err(Error::CalculationError("invalid aspect".into()));
    }
    let search = |target, limit| {
        crossing(jd, limit, 0.25, 360., |t| {
            Ok(angle_diff(lon(t, first)? - lon(t, second)?, target))
        })
    };
    let forward = search(angle, days)?;
    if angle == 0. || angle == 180. {
        return Ok(forward);
    }
    Ok(search(-angle, forward.map_or(days, |end| end - jd))?.or(forward))
}

pub(crate) fn void_of_course(jd: f64) -> Result<bool> {
    let end = next_ingress(jd, Planet::Moon, 4.)?
        .ok_or_else(|| Error::CalculationError("lunar ingress not bracketed".into()))?;
    // Relative lunar longitude increases monotonically over this short arc.
    // Test the open interval so neither the last exact aspect nor a contact
    // in the following sign counts.
    let start_moon = lon(jd, Planet::Moon)?;
    let end_moon = lon(end, Planet::Moon)?;
    for &body in Planet::all() {
        if matches!(body, Planet::Moon | Planet::TrueNode | Planet::MeanNode) {
            continue;
        }
        let start = start_moon - lon(jd, body)?;
        let advance = deg_norm(end_moon - lon(end, body)? - start);
        for angle in [0., 60., 90., 120., 180., 240., 270., 300.] {
            let gap = deg_norm(angle - start);
            if gap > 0. && gap < advance {
                return Ok(false);
            }
        }
    }
    Ok(true)
}

// Apparent solar center at -50 arcminutes, standard sea-level horizon.
fn daylight(noon: f64, lat: f64, lon_deg: f64) -> Result<(f64, f64)> {
    let (sin_lat, cos_lat) = lat.to_radians().sin_cos();
    let altitude = |t: f64| -> Result<f64> {
        let p = calc_ut(t, Planet::Sun, false)?;
        let tt = t + delta_t(t);
        let (psi, deps) = nutation(tt);
        let eps = obliquity(tt) + deps.to_radians();
        let sun = pol_to_cart(&[p.longitude.to_radians(), p.latitude.to_radians(), 1.]);
        let [ra, dec, _] = cart_to_pol(&coord_trans(&sun, -eps));
        let h = (armc(t, lon_deg) + psi * eps.cos()).to_radians() - ra;
        Ok(sin_lat * dec.sin() + cos_lat * dec.cos() * h.cos() + (50_f64 / 60.).to_radians().sin())
    };
    let midnight = altitude(noon - 0.5)?;
    let high = altitude(noon)?;
    if midnight >= 0. || high <= 0. || altitude(noon + 0.5)? >= 0. {
        return Err(Error::CalculationError(
            "no complete sunrise/sunset cycle".into(),
        ));
    }
    Ok((
        bisect(noon - 0.5, noon, midnight, &altitude)?,
        bisect(noon, noon + 0.5, high, &altitude)?,
    ))
}

/// Twelve unequal hours each for daylight and night. Longitude is east
/// positive. Weekday is taken at sunrise in local mean solar time.
pub fn planetary_hour_at(jd: f64, lat: f64, longitude: f64) -> Result<&'static str> {
    crate::validate_jd(jd)?;
    if !(-90.0..=90.).contains(&lat) || !(-180.0..=180.).contains(&longitude) {
        return Err(Error::CalculationError("invalid coordinates".into()));
    }
    let offset = longitude / 360.;
    let noon = (jd + offset + 0.5).floor() - offset;
    let (rise, set) = daylight(noon, lat, longitude)?;
    let (day, start, end, base) = if jd < rise {
        (noon - 1., daylight(noon - 1., lat, longitude)?.1, rise, 12)
    } else if jd < set {
        (noon, rise, set, 0)
    } else {
        (noon, set, daylight(noon + 1., lat, longitude)?.0, 12)
    };
    let index = ((jd - start) * 12. / (end - start)).floor() as u32;
    Ok(astrology::hour_ruler(day + offset, base + index))
}
