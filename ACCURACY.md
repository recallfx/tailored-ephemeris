# Accuracy improvement plan

1. Reproduce the baseline against Swiss Ephemeris (Moshier) in the published WASM interface. Add independent position and event fixtures. Compare 10 bodies at every UT midnight in 2027–2031 and monthly in 1925–2075. Target under one arcminute for each body and check sign and direction separately.
2. Replace calibrated Kepler orbits with physical ephemerides. Correct time conversion, apparent coordinates and speed calculations. Keep runtime calculations offline.
3. Check both kinds of eclipse against NASA for 2024–2031. Search for phase, ingress, aspect and station times. Use those calculations for void-of-course and fix aspect direction and duplication.
4. Reject undefined houses and invalid inputs. Add sunrise-based planetary hours alongside the existing clock-based API.
5. Verify the actual WASM package, update its types and docs, enforce checks in CI and publish measured errors and limitations here.

## Results

All five steps were implemented. The original and rebuilt WASM packages were
compared at 00:00 UT using pyswisseph 2.10.3.2, Swiss Ephemeris 2.10.03
with the Moshier and speed flags. Errors are the shortest angular differences
in apparent geocentric tropical longitude. The Moon and Sun are included.
Nodes, heliocentric coordinates and houses are separate calculations.

| Body | 2027–2031 daily before (″) | Daily after (″) | 1925–2075 monthly before (″) | Monthly after (″) |
|---|---:|---:|---:|---:|
| Sun | 37.527 | 0.090 | 78.945 | 0.103 |
| Moon | 20.399 | 8.651 | 396.838 | 14.169 |
| Mercury | 71.636 | 0.217 | 137.060 | 0.225 |
| Venus | 98.537 | 0.358 | 131.914 | 0.639 |
| Mars | 279.225 | 0.521 | 397.768 | 1.037 |
| Jupiter | 669.939 | 0.438 | 1065.679 | 3.121 |
| Saturn | 1022.749 | 0.343 | 1251.679 | 0.633 |
| Uranus | 61.271 | 2.695 | 483.591 | 0.983 |
| Neptune | 101.926 | 0.518 | 212.388 | 1.948 |
| Pluto | 166.213 | 0.418 | 1027.170 | 0.908 |

At the 1,826 daily samples the sign mismatch count fell from 9 to 0
and direction mismatches from 14 to 0. All 1,812 first-of-month samples
also agreed on signs and directions after the change. These maxima apply
only to sampled dates. A small timing error can still change a sign or
direction very close to a crossing.

### Event comparisons

The independent search in scripts/verify_events.py samples Swiss Ephemeris
at 12-hour intervals and refines sign changes by bisection. The comparison
covers January 1, 2027 through December 31, 2031 in UT.

| Event | Swiss crossings | WASM crossings | Largest absolute difference |
|---|---:|---:|---:|
| New, full and quarter Moons | 247 | 247 | 13.84 s |
| Sign changes, Sun through Pluto | 1,039 | 1,039 | 51.23 s |
| Stations, Mercury through Pluto | 92 | 92 | 206.51 s (Pluto) |

The event finder brackets angle crossings every six hours, phases and
stations daily. Two very close crossings between samples or an angle
touched without crossing can be missed. Numerical refinement cannot
eliminate errors in the position model or future Earth rotation estimates.
Aspect timing, void-of-course, sunrise and house tests cover selected examples.

The six-hour NASA date regression covers all 2,922 days in 2024–2031.
All 18 solar and 19 lunar dates match without additional dates. A UT
calendar lookup can differ from the observer's local date.

## Methods and reproduction

- The [JPL DE440s kernel](https://ssd.jpl.nasa.gov/ftp/eph/planets/bsp/de440s.bsp)
  is only needed to regenerate the nine tables. The generator verifies its
  SHA-256, converts heliocentric vectors to the mean ecliptic of date with
  ERFA, fits Chebyshev coefficients and quantizes them to signed 32-bit
  integers. The day spans, degrees and scales must match src/de440.rs.
  The Earth table holds the Earth-Moon barycenter. Rust subtracts the
  lunar contribution. The Moon itself uses an analytical periodic series.
- For a separate check at 06:00 TT daily in 1900–2100 the fitted vectors
  differed from the kernel by less than 0.06 arcseconds in direction.
  This measures interpolation alone, before observer and time corrections.
- Apparent positions use annual aberration, iterative planetary light time
  and IAU 2000B nutation. Central differences use the same positions on
  either side. Historical time conversion uses [Espenak and Meeus](https://eclipse.gsfc.nasa.gov/SEhelp/deltatpoly2004.html).
  From 2005 through 2100 it interpolates rounded five-year Delta-T values
  from Swiss Ephemeris. Predictions may change. The two calculations share
  this time reference.
- Fred Espenak's NASA/GSFC catalogs supply solar peaks for
  [1901–2000](https://eclipse.gsfc.nasa.gov/SEcat5/SE1901-2000.html) and
  [2001–2100](https://eclipse.gsfc.nasa.gov/SEcat5/SE2001-2100.html)
  and lunar peaks for [1901–2000](https://eclipse.gsfc.nasa.gov/LEcat5/LE1901-2000.html)
  and [2001–2100](https://eclipse.gsfc.nasa.gov/LEcat5/LE2001-2100.html).
  Subtract each catalog row's Delta-T from dynamical time to obtain UT.
  There are 452 solar and 457 lunar entries.
- Planetary hours use the [standard sunrise convention](https://aa.usno.navy.mil/faq/RST_defs)
  with the solar center 50 arcminutes below a level horizon. Local terrain
  and actual atmospheric conditions can shift sunrise and sunset.

Run the checks from the repository root with Rust, Node, wasm-pack and uv.

```sh
cargo test --locked --all-features
cargo clippy --locked --all-features --all-targets -- -D warnings
npm run build
npm test
uv run --python 3.12 scripts/verify.py
uv run --python 3.12 scripts/verify_events.py
```

Regeneration is optional. Review changes to reference values separately from
changes to the calculation code.

```sh
uv run --python 3.12 scripts/positions.py /path/to/de440s.bsp
python3 scripts/eclipses.py
uv run --python 3.12 scripts/verify.py --fixtures
```
