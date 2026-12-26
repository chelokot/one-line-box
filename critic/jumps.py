"""Does the line jump? jumps.py PROGRAM PATH STEPS

Turns the box by 0.3 degrees at STEPS places of PATH. Wherever some point of the line moves by more than 2 units,
the step is halved again and again, down to 0.3 / 4096 degrees. What still moves by more than 2 units is a jump.
"""
import subprocess
import sys
import tempfile
from multiprocessing import Pool
from pathlib import Path

import numpy as np
from scipy.spatial import cKDTree

PROGRAM, PATH, STEPS = sys.argv[1], sys.argv[2], int(sys.argv[3])
STEP = 0.3 / 360
HALVINGS = 12
ALLOWED = 2
# From one place on the line to the next where it is compared.
APART = 0.25


def line(t):
    with tempfile.NamedTemporaryFile(suffix=".svg") as file:
        subprocess.run([PROGRAM, "svg", file.name, f"{PATH}@{t!r}"], check=True)
        drawn = Path(file.name).read_text()
    points = drawn[drawn.index(' d="M') + 5 : drawn.index('Z"')].replace("L", " ").split()
    points = np.array(points, np.float64).reshape(-1, 2)
    points = np.vstack([points, points[:1]])
    ways = np.concatenate([[0], np.cumsum(np.hypot(*np.diff(points, axis=0).T))])
    places = np.arange(0, ways[-1], APART)
    points = np.stack([np.interp(places, ways, points[:, axis]) for axis in (0, 1)], 1)
    return points, cKDTree(points, balanced_tree=False)


def moved(a, b):
    return max(a[1].query(b[0])[0].max(), b[1].query(a[0])[0].max())


def jump(t, u, a, b, halvings):
    distance = moved(a, b)
    if distance <= ALLOWED or halvings == 0:
        return distance
    middle = (t + u) / 2
    between = line(middle)
    return max(jump(t, middle, a, between, halvings - 1), jump(middle, u, between, b, halvings - 1))


def largest(step):
    t = step / STEPS
    return jump(t, t + STEP, line(t), line(t + STEP), HALVINGS)


if __name__ == "__main__":
    with Pool(8) as pool:
        found = np.array(pool.map(largest, range(STEPS), 1))
    for limit in (2, 5, 10):
        print(f"steps with a jump above {limit} units: {(found > limit).sum()} of {STEPS}")
    print(f"largest: {found.max():.1f}")
