//! WebAssembly bindings for horoscope calculations
//!
//! Provides a JavaScript-compatible API matching sweph-wasm interface.

use serde::{Deserialize, Serialize};
use wasm_bindgen::prelude::*;

use crate::{astrology, calc_houses, calc_ut, constants, julian, Houses, Planet, Position};

#[wasm_bindgen(typescript_custom_section)]
const TYPES: &str = r#"
export interface Position {
  longitude: number; latitude: number; distance: number;
  longitudeSpeed: number; latitudeSpeed: number; distanceSpeed: number;
}
export interface Houses {
  cusps: number[]; ascendant: number; mc: number; armc: number; vertex: number;
}
export interface PlanetPosition {
  planetKey: string; longitude: number; latitude: number; distance: number;
  signKey: string; signDegree: number; isRetrograde: boolean; speed: number;
}
export interface Aspect {
  planet1Key: string; planet2Key: string; aspectKey: string; orb: number; isApplying: boolean;
}
export interface NatalChart {
  planets: PlanetPosition[]; houses: {houseNumber: number; cuspLongitude: number; signKey: string; signDegree: number}[];
  ascendant: number; midheaven: number; northNode: {longitude: number; signKey: string; signDegree: number};
}
export type OrbConfig = Partial<Record<'conjunction'|'opposition'|'square'|'trine'|'sextile'|'quincunx'|'semiSextile'|'semiSquare'|'sesquiquadrate'|'quintile', number>>;
"#;

fn js(value: &impl Serialize) -> Result<JsValue, JsError> {
    Ok(serde_wasm_bindgen::to_value(value)?)
}

fn planet(id: i32) -> Result<Planet, JsError> {
    Planet::from_i32(id).ok_or_else(|| JsError::new("Invalid planet identifier"))
}

/// Planet position result for JavaScript
#[derive(Serialize, Deserialize)]
pub struct JsPosition {
    pub longitude: f64,
    pub latitude: f64,
    pub distance: f64,
    #[serde(rename = "longitudeSpeed")]
    pub longitude_speed: f64,
    #[serde(rename = "latitudeSpeed")]
    pub latitude_speed: f64,
    #[serde(rename = "distanceSpeed")]
    pub distance_speed: f64,
}

impl From<Position> for JsPosition {
    fn from(p: Position) -> Self {
        JsPosition {
            longitude: p.longitude,
            latitude: p.latitude,
            distance: p.distance,
            longitude_speed: p.speed_longitude,
            latitude_speed: p.speed_latitude,
            distance_speed: p.speed_distance,
        }
    }
}

/// House calculation result for JavaScript
#[derive(Serialize, Deserialize)]
pub struct JsHouses {
    pub cusps: Vec<f64>,
    pub ascendant: f64,
    pub mc: f64,
    pub armc: f64,
    pub vertex: f64,
}

impl From<Houses> for JsHouses {
    fn from(h: Houses) -> Self {
        JsHouses {
            cusps: h.cusps[1..=12].to_vec(),
            ascendant: h.ascendant,
            mc: h.mc,
            armc: h.armc,
            vertex: h.vertex,
        }
    }
}

/// Calculate Julian Day from calendar date
///
/// # Arguments
/// * `year` - Year (negative for BC)
/// * `month` - Month (1-12)
/// * `day` - Day of month
/// * `hour` - Hour as decimal (0.0-24.0)
/// * `gregflag` - Calendar flag: 1 for Gregorian (default), 0 for Julian
///
/// # Returns
/// Julian Day number
#[wasm_bindgen(js_name = swe_julday)]
pub fn swe_julday(year: i32, month: i32, day: i32, hour: f64, gregflag: Option<i32>) -> f64 {
    let flag = gregflag.unwrap_or(constants::SE_GREG_CAL);
    julian::julday(year, month, day, hour, flag)
}

/// Convert Julian Day to calendar date
///
/// # Arguments
/// * `jd` - Julian Day number
/// * `gregflag` - Calendar flag: 1 for Gregorian (default), 0 for Julian
///
/// # Returns
/// Map with year, month, day, hour
#[wasm_bindgen(js_name = swe_revjul, unchecked_return_type="Map<string, number>")]
pub fn swe_revjul(jd: f64, gregflag: Option<i32>) -> Result<JsValue, JsError> {
    let flag = gregflag.unwrap_or(constants::SE_GREG_CAL);
    if !jd.is_finite() {
        return Err(JsError::new("Invalid Julian date"));
    }
    let (year, month, day, hour) = julian::revjul(jd, flag);

    let result = serde_json::json!({
        "year": year,
        "month": month,
        "day": day,
        "hour": hour
    });

    js(&result)
}

/// Calculate planet position
///
/// # Arguments
/// * `jd_ut` - Julian Day in Universal Time
/// * `ipl` - Planet number (0=Sun, 1=Moon, 2=Mercury, ..., 11=True Node)
/// * `iflag` - Calculation flags (256 = SEFLG_SPEED for speed calculation)
///
/// # Returns
/// Position object with longitude, latitude, distance, longitudeSpeed
#[wasm_bindgen(js_name = swe_calc_ut, unchecked_return_type="Position")]
pub fn swe_calc_ut(jd_ut: f64, ipl: i32, iflag: Option<i32>) -> Result<JsValue, JsError> {
    let speed = iflag.unwrap_or(0) & constants::SEFLG_SPEED != 0;
    js(&JsPosition::from(calc_ut(jd_ut, planet(ipl)?, speed)?))
}

/// Calculate house cusps (Placidus system)
///
/// # Arguments
/// * `jd_ut` - Julian Day in Universal Time
/// * `lat` - Geographic latitude in degrees
/// * `lon` - Geographic longitude in degrees
/// * `hsys` - House system (only 'P' for Placidus supported)
///
/// # Returns
/// Object with cusps array (12 elements), ascendant, mc, armc, vertex
#[wasm_bindgen(js_name = swe_houses, unchecked_return_type="Houses")]
pub fn swe_houses(
    jd_ut: f64,
    lat: f64,
    lon: f64,
    hsys: Option<String>,
) -> Result<JsValue, JsError> {
    if hsys.is_some_and(|s| !s.eq_ignore_ascii_case("P")) {
        return Err(JsError::new("Only Placidus houses are supported"));
    }
    js(&JsHouses::from(calc_houses(jd_ut, lat, lon)?))
}

/// Get planet name
#[wasm_bindgen(js_name = swe_get_planet_name)]
pub fn swe_get_planet_name(ipl: i32) -> String {
    match ipl {
        0 => "Sun".to_string(),
        1 => "Moon".to_string(),
        2 => "Mercury".to_string(),
        3 => "Venus".to_string(),
        4 => "Mars".to_string(),
        5 => "Jupiter".to_string(),
        6 => "Saturn".to_string(),
        7 => "Uranus".to_string(),
        8 => "Neptune".to_string(),
        9 => "Pluto".to_string(),
        10 => "Mean Node".to_string(),
        11 => "True Node".to_string(),
        14 => "Earth".to_string(),
        _ => format!("Planet {}", ipl),
    }
}

/// Planet constants for JavaScript
#[wasm_bindgen]
pub struct SE {
    _private: (),
}

#[wasm_bindgen]
#[allow(non_snake_case)]
impl SE {
    #[wasm_bindgen(getter)]
    pub fn SUN() -> i32 {
        0
    }

    #[wasm_bindgen(getter)]
    pub fn MOON() -> i32 {
        1
    }

    #[wasm_bindgen(getter)]
    pub fn MERCURY() -> i32 {
        2
    }

    #[wasm_bindgen(getter)]
    pub fn VENUS() -> i32 {
        3
    }

    #[wasm_bindgen(getter)]
    pub fn MARS() -> i32 {
        4
    }

    #[wasm_bindgen(getter)]
    pub fn JUPITER() -> i32 {
        5
    }

    #[wasm_bindgen(getter)]
    pub fn SATURN() -> i32 {
        6
    }

    #[wasm_bindgen(getter)]
    pub fn URANUS() -> i32 {
        7
    }

    #[wasm_bindgen(getter)]
    pub fn NEPTUNE() -> i32 {
        8
    }

    #[wasm_bindgen(getter)]
    pub fn PLUTO() -> i32 {
        9
    }

    #[wasm_bindgen(getter)]
    pub fn MEAN_NODE() -> i32 {
        10
    }

    #[wasm_bindgen(getter)]
    pub fn TRUE_NODE() -> i32 {
        11
    }

    #[wasm_bindgen(getter)]
    pub fn EARTH() -> i32 {
        14
    }

    #[wasm_bindgen(getter)]
    pub fn GREG_CAL() -> i32 {
        1
    }

    #[wasm_bindgen(getter)]
    pub fn JUL_CAL() -> i32 {
        0
    }

    #[wasm_bindgen(getter)]
    pub fn FLG_SPEED() -> i32 {
        256
    }
}

/// Batch calculation for multiple planets
///
/// # Arguments
/// * `jd_ut` - Julian Day in Universal Time
/// * `planets` - Array of planet numbers
/// * `iflag` - Calculation flags
///
/// # Returns
/// Map from planet numbers to position objects
#[wasm_bindgen(js_name = swe_calc_ut_batch, unchecked_return_type="Map<number, Position>")]
pub fn swe_calc_ut_batch(
    jd_ut: f64,
    planets: &[i32],
    iflag: Option<i32>,
) -> Result<JsValue, JsError> {
    let speed = iflag.unwrap_or(0) & constants::SEFLG_SPEED != 0;
    let mut result = std::collections::BTreeMap::new();
    for &id in planets {
        result.insert(id, JsPosition::from(calc_ut(jd_ut, planet(id)?, speed)?));
    }
    js(&result)
}

/// Calculate all planets at once
///
/// # Arguments
/// * `jd_ut` - Julian Day in Universal Time
/// * `iflag` - Calculation flags
///
/// # Returns
/// Map with all planet positions
#[wasm_bindgen(js_name = swe_calc_ut_all, unchecked_return_type="Map<number, Position>")]
pub fn swe_calc_ut_all(jd_ut: f64, iflag: Option<i32>) -> Result<JsValue, JsError> {
    let all_planets = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 11]; // All planets + True Node
    swe_calc_ut_batch(jd_ut, &all_planets, iflag)
}

// ============================================================================
// High-Level Astrological Functions
// These return ready-to-use data structures
// ============================================================================

/// Planet position with derived data for JavaScript
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JsPlanetPosition {
    pub planet_key: String,
    pub longitude: f64,
    pub latitude: f64,
    pub distance: f64,
    pub sign_key: String,
    pub sign_degree: f64,
    pub is_retrograde: bool,
    pub speed: f64,
}

/// House cusp with derived data for JavaScript
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JsHouseCusp {
    pub house_number: u8,
    pub cusp_longitude: f64,
    pub sign_key: String,
    pub sign_degree: f64,
}

/// Complete natal chart for JavaScript
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JsNatalChart {
    pub planets: Vec<JsPlanetPosition>,
    pub houses: Vec<JsHouseCusp>,
    pub ascendant: f64,
    pub midheaven: f64,
    pub north_node: JsNorthNode,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JsNorthNode {
    pub longitude: f64,
    pub sign_key: String,
    pub sign_degree: f64,
}

/// Computed aspect for JavaScript
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JsAspect {
    pub planet1_key: String,
    pub planet2_key: String,
    pub aspect_key: String,
    pub orb: f64,
    pub is_applying: bool,
}

/// Orb configuration for JavaScript
/// Pass this to aspect calculation functions to use custom orbs
#[derive(Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct JsOrbConfig {
    #[serde(default = "default_major_orb")]
    pub conjunction: f64,
    #[serde(default = "default_major_orb")]
    pub opposition: f64,
    #[serde(default = "default_major_orb")]
    pub square: f64,
    #[serde(default = "default_major_orb")]
    pub trine: f64,
    #[serde(default = "default_sextile_orb")]
    pub sextile: f64,
    #[serde(default = "default_quincunx_orb")]
    pub quincunx: f64,
    #[serde(default = "default_minor_orb")]
    pub semi_sextile: f64,
    #[serde(default = "default_minor_orb")]
    pub semi_square: f64,
    #[serde(default = "default_minor_orb")]
    pub sesquiquadrate: f64,
    #[serde(default = "default_minor_orb")]
    pub quintile: f64,
}

fn default_major_orb() -> f64 {
    8.0
}
fn default_sextile_orb() -> f64 {
    6.0
}
fn default_quincunx_orb() -> f64 {
    5.0
}
fn default_minor_orb() -> f64 {
    4.0
}

impl From<JsOrbConfig> for astrology::OrbConfig {
    fn from(js: JsOrbConfig) -> Self {
        astrology::OrbConfig {
            conjunction: js.conjunction,
            opposition: js.opposition,
            square: js.square,
            trine: js.trine,
            sextile: js.sextile,
            quincunx: js.quincunx,
            semi_sextile: js.semi_sextile,
            semi_square: js.semi_square,
            sesquiquadrate: js.sesquiquadrate,
            quintile: js.quintile,
        }
    }
}

/// Heliocentric chart for JavaScript (planets only, no houses/angles)
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JsHeliocentricChart {
    pub planets: Vec<JsPlanetPosition>,
}

fn positions(items: Vec<astrology::PlanetPosition>) -> Vec<JsPlanetPosition> {
    items
        .into_iter()
        .map(|p| JsPlanetPosition {
            planet_key: p.planet_key.into(),
            longitude: p.longitude,
            latitude: p.latitude,
            distance: p.distance,
            sign_key: p.sign_key.into(),
            sign_degree: p.sign_degree,
            is_retrograde: p.is_retrograde,
            speed: p.speed,
        })
        .collect()
}

/// Get all planetary positions at a given time
///
/// Returns array of planet positions with sign, degree, and retrograde status
#[wasm_bindgen(js_name = getAllPlanetaryPositions, unchecked_return_type="PlanetPosition[]")]
pub fn get_all_planetary_positions(jd_ut: f64) -> Result<JsValue, JsError> {
    js(&positions(astrology::get_all_planetary_positions(jd_ut)?))
}

/// Get complete natal chart
///
/// # Arguments
/// * `jd_ut` - Julian Day in Universal Time
/// * `lat` - Geographic latitude
/// * `lon` - Geographic longitude
///
/// # Returns
/// Complete natal chart with planets, houses, angles, and north node
#[wasm_bindgen(js_name = getNatalChart, unchecked_return_type="NatalChart")]
pub fn get_natal_chart(jd_ut: f64, lat: f64, lon: f64) -> Result<JsValue, JsError> {
    let chart = astrology::get_natal_chart(jd_ut, lat, lon)?;
    js(&JsNatalChart {
        planets: positions(chart.planets),
        houses: chart
            .houses
            .iter()
            .map(|h| JsHouseCusp {
                house_number: h.house_number,
                cusp_longitude: h.cusp_longitude,
                sign_key: h.sign_key.into(),
                sign_degree: h.sign_degree,
            })
            .collect(),
        ascendant: chart.ascendant,
        midheaven: chart.midheaven,
        north_node: JsNorthNode {
            longitude: chart.north_node_longitude,
            sign_key: chart.north_node_sign.into(),
            sign_degree: chart.north_node_degree,
        },
    })
}

/// Get heliocentric planetary positions at a given time
///
/// Returns array of planet positions for Earth + Mercury through Pluto (9 planets).
/// All positions are heliocentric (relative to the Sun).
/// isRetrograde is always false (no retrograde in heliocentric frame).
///
/// # Arguments
/// * `jd_ut` - Julian Day in Universal Time
///
/// # Returns
/// Array of planet positions with sign, degree, speed, and isRetrograde (always false)
#[wasm_bindgen(js_name = getHeliocentricPositions, unchecked_return_type="PlanetPosition[]")]
pub fn get_heliocentric_positions(jd_ut: f64) -> Result<JsValue, JsError> {
    js(&positions(astrology::get_all_heliocentric_positions(
        jd_ut,
    )?))
}

/// Get heliocentric chart
///
/// Returns a chart with only planets (no houses, ascendant, or midheaven
/// since those are geocentric concepts).
///
/// # Arguments
/// * `jd_ut` - Julian Day in Universal Time
///
/// # Returns
/// Heliocentric chart with planets array
#[wasm_bindgen(js_name = getHeliocentricChart, unchecked_return_type="{ planets: PlanetPosition[] }")]
pub fn get_heliocentric_chart(jd_ut: f64) -> Result<JsValue, JsError> {
    js(&JsHeliocentricChart {
        planets: positions(astrology::get_all_heliocentric_positions(jd_ut)?),
    })
}

/// Calculate moon phase
///
/// # Arguments
/// * `jd_ut` - Julian Day in Universal Time
///
/// # Returns
/// Moon phase key: "new_moon", "waxing_crescent", etc.
#[wasm_bindgen(js_name = getMoonPhase)]
pub fn get_moon_phase(jd_ut: f64) -> Result<String, JsError> {
    Ok(astrology::calculate_moon_phase(jd_ut)?.as_str().into())
}

/// Get eclipse type at a given moment
///
/// # Arguments
/// * `jd_ut` - Julian Day in Universal Time
///
/// # Returns
/// "solar_eclipse", "lunar_eclipse", or "none"
#[wasm_bindgen(js_name = getEclipseType)]
pub fn get_eclipse_type(jd_ut: f64) -> Result<String, JsError> {
    Ok(astrology::get_eclipse_type(jd_ut)?
        .map_or("none", |e| e.as_str())
        .into())
}

/// Check if a given moment is near a solar or lunar eclipse
///
/// # Arguments
/// * `jd_ut` - Julian Day in Universal Time
///
/// # Returns
/// true if eclipse conditions are met
#[wasm_bindgen(js_name = isEclipse)]
pub fn is_eclipse(jd_ut: f64) -> Result<bool, JsError> {
    Ok(astrology::is_eclipse(jd_ut)?)
}

/// Get zodiac sign from longitude
///
/// # Arguments
/// * `longitude` - Ecliptic longitude (0-360)
///
/// # Returns
/// Sign key: "aries", "taurus", etc.
#[wasm_bindgen(js_name = getSignFromLongitude)]
pub fn get_sign_from_longitude(longitude: f64) -> Result<String, JsError> {
    if !longitude.is_finite() {
        return Err(JsError::new("Invalid longitude"));
    }
    Ok(astrology::get_sign_from_longitude(longitude).to_string())
}

/// Check if Moon is void-of-course
///
/// # Arguments
/// * `jd_ut` - Julian Day in Universal Time
///
/// # Returns
/// true if Moon is void-of-course
#[wasm_bindgen(js_name = isVoidOfCourseMoon)]
pub fn is_void_of_course_moon(jd_ut: f64) -> Result<bool, JsError> {
    Ok(astrology::is_void_of_course_moon(jd_ut)?)
}

fn checked_jd(year: i32, month: i32, day: i32, hour: f64) -> Result<f64, JsError> {
    let jd = julian::julday_greg(year, month, day, hour);
    let (y, m, d, _) = julian::revjul(jd, 1);
    if !(0.0..24.).contains(&hour) || (year, month, day) != (y, m, d) {
        return Err(JsError::new("Invalid date or time"));
    }
    Ok(jd)
}

/// Legacy equal clock hours. Use planetaryHourAt for sunrise-based hours.
///
/// # Arguments
/// * `year` - Year
/// * `month` - Month (1-12)
/// * `day` - Day of month
/// * `hour` - Hour (0-23)
///
/// # Returns
/// Planet key ruling that hour: "sun", "moon", "mars", etc.
#[wasm_bindgen(js_name = getPlanetaryHourRuler)]
pub fn get_planetary_hour_ruler(
    year: i32,
    month: i32,
    day: i32,
    hour: u32,
) -> Result<String, JsError> {
    checked_jd(year, month, day, hour as f64)?;
    Ok(astrology::get_planetary_hour_ruler(year, month, day, hour).to_string())
}

fn orbs(value: JsValue) -> Result<astrology::OrbConfig, JsError> {
    if value.is_null() || value.is_undefined() {
        return Ok(astrology::OrbConfig::default());
    }
    let cfg: JsOrbConfig = serde_wasm_bindgen::from_value(value)?;
    let result: astrology::OrbConfig = cfg.into();
    if astrology::AspectType::all()
        .iter()
        .any(|a| !(0.0..=180.).contains(&result.get_orb(*a)))
    {
        return Err(JsError::new("Invalid aspect orb"));
    }
    Ok(result)
}

fn aspects(
    first: &[astrology::PlanetPosition],
    second: &[astrology::PlanetPosition],
    config: JsValue,
) -> Result<JsValue, JsError> {
    let items = astrology::compute_aspects_with_orbs(first, second, &orbs(config)?);
    let output: Vec<_> = items
        .iter()
        .map(|a| JsAspect {
            planet1_key: a.planet1_key.into(),
            planet2_key: a.planet2_key.into(),
            aspect_key: a.aspect_type.as_str().into(),
            orb: a.orb,
            is_applying: a.is_applying,
        })
        .collect();
    js(&output)
}

#[wasm_bindgen(js_name = computeTransitAspects, unchecked_return_type="Aspect[]")]
pub fn compute_transit_aspects(
    jd_transit: f64,
    #[wasm_bindgen(unchecked_param_type = "PlanetPosition[]")] natal_positions: JsValue,
) -> Result<JsValue, JsError> {
    compute_transit_aspects_with_orbs(jd_transit, natal_positions, JsValue::UNDEFINED)
}

#[wasm_bindgen(js_name = computeTransitAspectsWithOrbs, unchecked_return_type="Aspect[]")]
pub fn compute_transit_aspects_with_orbs(
    jd_transit: f64,
    #[wasm_bindgen(unchecked_param_type = "PlanetPosition[]")] natal_positions: JsValue,
    #[wasm_bindgen(unchecked_param_type = "OrbConfig")] orb_config: JsValue,
) -> Result<JsValue, JsError> {
    let transit = astrology::get_all_planetary_positions(jd_transit)?;
    let input: Vec<JsPlanetPosition> = serde_wasm_bindgen::from_value(natal_positions)?;
    let mut natal = Vec::with_capacity(input.len());
    for p in input {
        let key = astrology::PLANET_KEYS
            .iter()
            .copied()
            .find(|&k| k == p.planet_key)
            .ok_or_else(|| JsError::new("Unknown natal planet key"))?;
        if !p.longitude.is_finite() {
            return Err(JsError::new("Invalid natal longitude"));
        }
        natal.push(astrology::PlanetPosition {
            planet_key: key,
            longitude: p.longitude,
            latitude: p.latitude,
            distance: p.distance,
            sign_key: astrology::get_sign_from_longitude(p.longitude),
            sign_degree: astrology::get_sign_degree(p.longitude),
            is_retrograde: p.is_retrograde,
            speed: p.speed,
        });
    }
    aspects(&transit, &natal, orb_config)
}

#[wasm_bindgen(js_name = computeMundaneAspects, unchecked_return_type="Aspect[]")]
pub fn compute_mundane_aspects(jd_ut: f64) -> Result<JsValue, JsError> {
    compute_mundane_aspects_with_orbs(jd_ut, JsValue::UNDEFINED)
}

#[wasm_bindgen(js_name = computeMundaneAspectsWithOrbs, unchecked_return_type="Aspect[]")]
pub fn compute_mundane_aspects_with_orbs(
    jd_ut: f64,
    #[wasm_bindgen(unchecked_param_type = "OrbConfig")] orb_config: JsValue,
) -> Result<JsValue, JsError> {
    let items = astrology::get_all_planetary_positions(jd_ut)?;
    aspects(&items, &items, orb_config)
}

#[wasm_bindgen(js_name = computeNatalAspectsWithOrbs, unchecked_return_type="Aspect[]")]
pub fn compute_natal_aspects_with_orbs(
    jd_ut: f64,
    lat: f64,
    lon: f64,
    #[wasm_bindgen(unchecked_param_type = "OrbConfig")] orb_config: JsValue,
) -> Result<JsValue, JsError> {
    let items = astrology::get_natal_chart(jd_ut, lat, lon)?.planets;
    aspects(&items, &items, orb_config)
}

#[wasm_bindgen(js_name = nextMoonPhase)]
pub fn next_moon_phase(jd: f64, angle: f64) -> Result<f64, JsError> {
    Ok(crate::events::next_moon_phase(jd, angle)?)
}

#[wasm_bindgen(js_name = nextIngress)]
pub fn next_ingress(jd: f64, id: i32, days: f64) -> Result<Option<f64>, JsError> {
    Ok(crate::events::next_ingress(jd, planet(id)?, days)?)
}

#[wasm_bindgen(js_name = nextStation)]
pub fn next_station(jd: f64, id: i32, days: f64) -> Result<Option<f64>, JsError> {
    Ok(crate::events::next_station(jd, planet(id)?, days)?)
}

#[wasm_bindgen(js_name = nextAspect)]
pub fn next_aspect(
    jd: f64,
    first: i32,
    second: i32,
    angle: f64,
    days: f64,
) -> Result<Option<f64>, JsError> {
    Ok(crate::events::next_aspect(
        jd,
        planet(first)?,
        planet(second)?,
        angle,
        days,
    )?)
}

#[wasm_bindgen(js_name = planetaryHourAt)]
pub fn planetary_hour_at(jd: f64, lat: f64, lon: f64) -> Result<String, JsError> {
    Ok(crate::events::planetary_hour_at(jd, lat, lon)?.into())
}

#[wasm_bindgen(js_name = eclipsePeakOnDate)]
pub fn eclipse_peak_on_date(jd: f64) -> Result<Option<f64>, JsError> {
    Ok(astrology::eclipse_on_date(jd)?.map(|(peak, _)| peak))
}

/// Basic chart result for JavaScript
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JsBasicChart {
    pub sun_sign: String,
    pub moon_sign: String,
    pub rising_sign: String,
}

/// Calculate basic chart (sun, moon, rising signs)
///
/// Quick calculation for sun sign, moon sign, and rising sign
#[wasm_bindgen(js_name = calculateChart, unchecked_return_type="{ sunSign: string; moonSign: string; risingSign: string }")]
pub fn calculate_chart(
    year: i32,
    month: i32,
    day: i32,
    hour: f64,
    lat: f64,
    lon: f64,
) -> Result<JsValue, JsError> {
    let jd = checked_jd(year, month, day, hour)?;

    let sun = calc_ut(jd, Planet::Sun, false)?;
    let moon = calc_ut(jd, Planet::Moon, false)?;
    let houses = calc_houses(jd, lat, lon)?;
    let result = JsBasicChart {
        sun_sign: astrology::get_sign_from_longitude(sun.longitude).to_string(),
        moon_sign: astrology::get_sign_from_longitude(moon.longitude).to_string(),
        rising_sign: astrology::get_sign_from_longitude(houses.ascendant).to_string(),
    };

    js(&result)
}

/// Get planet's house placement
///
/// # Arguments
/// * `planet_longitude` - Planet's ecliptic longitude
/// * `house_cusps` - Array of 12 house cusp longitudes
///
/// # Returns
/// House number (1-12)
#[wasm_bindgen(js_name = getPlanetInHouse)]
pub fn get_planet_in_house(planet_longitude: f64, house_cusps: &[f64]) -> Result<u8, JsError> {
    if house_cusps.len() != 12 {
        return Err(JsError::new("Expected 12 house cusps"));
    }

    let cusps: Vec<astrology::HouseCusp> = house_cusps
        .iter()
        .enumerate()
        .map(|(i, &lon)| astrology::HouseCusp {
            house_number: (i + 1) as u8,
            cusp_longitude: lon,
            sign_key: astrology::get_sign_from_longitude(lon),
            sign_degree: astrology::get_sign_degree(lon),
        })
        .collect();

    match astrology::get_planet_in_house(planet_longitude, &cusps) {
        0 => Err(JsError::new("Invalid house cusps or longitude")),
        n => Ok(n),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_julday() {
        let jd = swe_julday(2000, 1, 1, 12.0, Some(1));
        assert!((jd - 2451545.0).abs() < 0.0001);
    }
}
