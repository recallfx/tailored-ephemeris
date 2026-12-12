# /// script
# dependencies = ["pyswisseph==2.10.3.2"]
# ///
"""Compare all 2027–2031 WASM events in chronological order with Swiss Ephemeris."""
import json
import subprocess
import swisseph as swe

js = """
import * as e from './pkg/tailored_ephemeris.js'
import fs from 'node:fs'
e.initSync({module:fs.readFileSync('pkg/tailored_ephemeris_bg.wasm')})
const jd = 2461406.5, end = jd + 1826
for (const name of ['nextStation', 'nextIngress', 'nextMoonPhase']) {
  const planets = Array.from({length:10}, (_,i) => i)
  const args = name === 'nextMoonPhase' ? [0,90,180,270] : planets.slice(name === 'nextStation' ? 2 : 0)
  for (const id of args) {
    let next = jd
    const events = []
    while ((next = e[name](next, id, end-next)) && next < end) {
      if (events.length > 1200) throw Error('Event search did not advance')
      events.push(next)
    }
    console.log(JSON.stringify([name,id,events]))
  }
}
"""


def pos(jd, planet):
    return swe.calc_ut(jd, planet, swe.FLG_MOSEPH | swe.FLG_SPEED)[0]


def reference(name, arg):
    def value(jd):
        if name == "nextMoonPhase":
            return (pos(jd, 1)[0] - pos(jd, 0)[0] - arg + 180) % 360 - 180
        if name == "nextStation":
            return pos(jd, arg)[3]
        return (pos(jd, arg)[0] + 15) % 30 - 15

    lo = 2461406.5
    a = value(lo)
    for _ in range(1826 * 2):
        hi = lo + 0.5
        b = value(hi)
        if a*b < 0 and abs(a-b) < (15 if name == "nextIngress" else 180):
            left, right = lo, hi
            for _ in range(22):
                mid = (left + right) / 2
                if value(mid)*a > 0:
                    left = mid
                else:
                    right = mid
            yield mid
        lo, a = hi, b


output = subprocess.check_output(["node", "--input-type=module", "-e", js], text=True)
for line in output.splitlines():
    name, arg, events = json.loads(line)
    expected = list(reference(name, arg))
    assert len(events) == len(expected), (name, arg, len(events), len(expected))
    error = max((abs(x-y)*86400 for x,y in zip(events, expected)), default=0)
    print(f"{name} {arg}: {len(events)} crossings, maximum difference {error:.2f} seconds")
    assert error < {"nextMoonPhase": 30, "nextStation": 300, "nextIngress": 90}[name]
