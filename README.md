# tailored-ephemeris

Offline Rust and WebAssembly calculations for natal charts, transits and astronomical events. Positions use Universal Time Julian days, tropical ecliptic longitude and latitude in degrees, and distances in AU. Speeds are per day. Geographic longitude is positive east.

## Accuracy and coverage

- **1900–2100** — Planetary positions use compressed fits to [NASA JPL DE440s](https://ssd.jpl.nasa.gov/planets/eph_export.html). Other years use a lower-accuracy Kepler model. The Moon uses a periodic series. Geocentric calculations include nutation, with light time and annual aberration for planets.
- **1901–2100** — Offline [solar](https://eclipse.gsfc.nasa.gov/SEcat5/SE2001-2100.html) and [lunar](https://eclipse.gsfc.nasa.gov/LEcat5/LE2001-2100.html) eclipse catalogs from Fred Espenak, NASA/GSFC. All global events are included, even penumbral eclipses. Local visibility and contact times are outside scope.
- **2027–2031 comparison** — Against Swiss Ephemeris 2.10.03 (Moshier) at every UT midnight, the largest longitude difference was 8.66 arcseconds or less across the Sun, Moon and eight planets. Sign and direction agreed in all 18,260 comparisons. These are sample results. See [measurements and limitations](https://github.com/recallfx/tailored-ephemeris/blob/main/ACCURACY.md).

## Rust

```rust
use tailored_ephemeris::{astrology, calc_ut, events, julday_greg, Planet};

fn example() -> tailored_ephemeris::Result<()> {
    let jd = julday_greg(2027, 1, 1, 0.0);
    let mercury = calc_ut(jd, Planet::Mercury, true)?;
    let chart = astrology::get_natal_chart(jd, 54.69, 25.28)?;
    let aspects = astrology::compute_aspects(&chart.planets, &chart.planets);
    let full_moon = events::next_moon_phase(jd, 180.0)?;
    let eclipse = astrology::eclipse_on_date(full_moon)?;
    Ok(())
}
```

Pass the same slice twice for unique same-chart aspects. For transits pass the moving positions first and fixed natal positions second. Individual Rust house placements return 0 for invalid cusp data. Placidus calculations return an error for polar latitudes or failed convergence.

## JavaScript and TypeScript

Build with `npm run build` using Rust, the wasm32-unknown-unknown target and wasm-pack. The package includes TypeScript declarations. The WASM binary is about 1.21 MB before compression and 0.67 MB gzipped. No network connection is needed once loaded.

```js
import init, {
  swe_julday, swe_calc_ut, swe_houses, getNatalChart, nextMoonPhase,
  nextStation, nextIngress, nextAspect, eclipsePeakOnDate, getEclipseType,
  planetaryHourAt
} from './pkg/tailored_ephemeris.js'

await init()
const jd = swe_julday(2027, 1, 1, 0)
const sun = swe_calc_ut(jd, 0, 256)
console.log(sun.longitude, sun.longitudeSpeed, sun.latitudeSpeed, sun.distanceSpeed)
const { cusps, ascendant, mc } = swe_houses(jd, 54.69, 25.28, 'P')
const chart = getNatalChart(jd, 54.69, 25.28)
const fullMoon = nextMoonPhase(jd, 180)
const mercuryStation = nextStation(jd, 2, 90)
const moonIngress = nextIngress(jd, 1, 4)
const square = nextAspect(jd, 1, 2, 90, 30)
const hour = planetaryHourAt(jd, 54.69, 25.28)
const peak = eclipsePeakOnDate(swe_julday(2027, 2, 20, 0))
if (peak !== undefined) console.log(peak, getEclipseType(peak))
```

### Event semantics

- `nextMoonPhase` accepts directed elongation in degrees. Use 0, 90, 180 and 270 for the four principal phases. `getMoonPhase` gives the nearest of eight phase labels.
- `nextStation`, `nextIngress` and `nextAspect` return UT Julian days after the start or `undefined` when no crossing is found. The final parameter is a search window of 0–3660 days. Station searches support Mercury through Pluto. Aspect angles are unsigned, from 0 to 180 degrees.
- `eclipsePeakOnDate` looks up the whole UT date. For compatibility with six-hour sampling, `getEclipseType` and `isEclipse` flag only samples within six hours of greatest eclipse on that UT date. The window is a calendar convention.
- `isVoidOfCourseMoon` checks for exact conjunctions, sextiles, squares, trines or oppositions before the Moon's next sign change, using the Sun and Mercury through Pluto.
- `planetaryHourAt` divides sunrise to sunset and sunset to sunrise into twelve intervals each. It uses local mean solar dates and a standard sea-level horizon. It throws if a complete cycle is unavailable. The older `getPlanetaryHourRuler` uses equal clock hours starting at midnight.

### Migration notes

- WASM calculation failures now throw JavaScript errors. Handle invalid planets, unknown natal keys, invalid house data, unsupported house systems and eclipse dates outside the catalog.
- Same-chart aspects appear once. Phase labels now center on their nominal angles. Expect changes near boundaries.
- Rust callers with exhaustive matches on `Planet` should handle `MeanNode` (ID 10). The standard chart still includes the true node (ID 11) separately from the ten bodies.
- Low-level batch and reverse Julian results are JavaScript Maps. Rust cusps are indexed 1–12. JavaScript returns a 12-element array starting at index 0.

## License

GPL-3.0. See [LICENSE](LICENSE) and [third-party notices](THIRD_PARTY_NOTICES.md).
