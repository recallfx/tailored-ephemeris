# /// script
# dependencies = ["pyswisseph==2.10.3.2"]
# ///
"""uv run scripts/verify.py [--fixtures] from the repository root."""
import datetime
import subprocess
import sys
import json
from pathlib import Path
import swisseph as swe


def reference(jd, planet):
    return swe.calc_ut(jd, planet, swe.FLG_MOSEPH | swe.FLG_SPEED)[0]


if "--fixtures" in sys.argv:
    with Path("tests/reference.csv").open("w") as out:
        print("jd,planet,longitude,latitude,distance,speed", file=out)
        for date in ["1925-06-01", "1948-10-01", "1950-01-01", "1970-01-01",
                     "2000-01-01", "2027-04-13", "2028-04-12", "2029-11-17",
                     "2030-10-23", "2031-03-26", "2050-01-01", "2075-10-01"]:
            jd = datetime.date.fromisoformat(date).toordinal() + 1721424.5
            for planet in range(10):
                print(jd, planet, *reference(jd, planet)[:4], sep=",", file=out)
    sys.exit()

js = """
import * as e from './pkg/tailored_ephemeris.js'
import fs from 'node:fs'
e.initSync({module:fs.readFileSync('pkg/tailored_ephemeris_bg.wasm')})
for (let d=Date.UTC(1925,0);d<Date.UTC(2076,0);d+=86400000) {
  const date=new Date(d).toISOString().slice(0,10), jd=2440587.5+d/86400000
  if (date.endsWith('-01') || (date>='2027' && date<'2032'))
    console.log(JSON.stringify([date,jd,e.getAllPlanetaryPositions(jd)]))
}
"""
rows = [json.loads(line) for line in subprocess.check_output(
    ["node", "--input-type=module", "-e", js], text=True).splitlines()]
failed = False
for label, samples in [
    ("2027–2031 daily", [r for r in rows if "2027" <= r[0] < "2032"]),
    ("1925–2075 monthly", [r for r in rows if r[0].endswith("-01")])
]:
    print(label, len(samples), "dates. Maximum longitude error (arcsec), sign and direction differences")
    for p in range(10):
        errors = []
        signs = directions = 0
        for date, jd, positions in samples:
            pos = positions[p]
            x = pos["longitude"]
            y, _, _, v, *_ = reference(jd, p)
            errors.append((abs((x-y+180) % 360-180)*3600, date))
            signs += x//30 != y//30
            directions += pos["isRetrograde"] != (v < 0)
        err, when = max(errors)
        print(f"{swe.get_planet_name(p):8} {err:8.3f} {when} {signs:3} {directions:3}")
        failed |= err >= (20 if p == 1 else 5) or signs != 0 or directions != 0
sys.exit(int(failed))
