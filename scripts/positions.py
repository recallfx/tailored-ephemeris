# /// script
# dependencies = ["jplephem==2.24", "numpy==2.5.5", "pyerfa==2.0.1.5"]
# ///
"""uv run scripts/positions.py /path/to/de440s.bsp
Source https://ssd.jpl.nasa.gov/ftp/eph/planets/bsp/de440s.bsp
Store heliocentric XYZ in the mean ecliptic of date (AU), using one
Chebyshev series per axis per interval. Endpoints are shared Lobatto nodes.
"""
import hashlib
import sys
from pathlib import Path

import erfa
import numpy as np
from jplephem.spk import SPK

path = Path(sys.argv[1])
assert hashlib.sha256(path.read_bytes()).hexdigest() == "c1c7feeab882263fc493a9d5a5b2ddd71b54826cdf65d8d17a76126b260a49f2"
kernel = SPK.open(str(path))
start = 2415018.5  # two days before 1900, allowing light time
end = 2488436.5    # 2101 plus two days
# DE target, interval days, polynomial degree, integer scale
bodies = [(1, 26, 16, 2e9), (2, 96, 13, 2e9), (3, 104, 13, 2e9),
          (4, 160, 14, 1e9), (5, 600, 12, 3e8), (6, 800, 12, 2e8),
          (7, 1200, 12, 1e8), (8, 1600, 12, 6e7), (9, 1600, 12, 4e7)]
for body, days, degree, scale in bodies:
    x = np.cos(np.pi * np.arange(degree + 1) / degree)
    periods = np.arange(start, end, days)
    t = (periods[:, None] + (x + 1) * days / 2).ravel()
    # Target 3 is the Earth-Moon barycenter. Rust subtracts the lunar term.
    xyz = (kernel[0, body].compute(t) - kernel[0, 10].compute(t)).T
    ecliptic = np.einsum("ijk,ik->ij", erfa.ecm06(t, 0), xyz) / 149597870.7
    samples = ecliptic.reshape(len(periods), -1, 3)
    coeff = np.linalg.solve(np.polynomial.chebyshev.chebvander(x, degree), samples)
    packed = np.rint(coeff * scale)
    assert np.abs(packed).max() < 2**31
    packed.astype("<i4").tofile(f"src/data/{body}.bin")
