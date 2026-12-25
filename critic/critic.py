import sys
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw
from scipy import ndimage as nd
from sklearn.ensemble import ExtraTreesClassifier
from sklearn.metrics import roc_auc_score

from normalize import render

PITCH = 12.0
WINDOW = 5 * PITCH
NAMES = [
    "turn_mean", "turn_p90", "tips_per_length", "tip_sharpness", "straight_mean", "straight_p90", "straight_max",
    "gap_p10", "gap_p50", "gap_p90", "gap_spread", "alone_share", "one_sided_share", "packed_share",
    "stroke_length_mean", "stroke_length_spread", "short_stroke_share", "neighbour_stroke_change",
    "ink_density", "void_p90", "bend_mid_stroke", "direction_order",
]


def walk(line):
    rows, columns = np.nonzero(line)
    todo = set(zip(rows.tolist(), columns.tolist()))
    steps = [(0, 1), (1, 0), (0, -1), (-1, 0), (1, 1), (1, -1), (-1, 1), (-1, -1)]

    def extend(at):
        path = []
        while True:
            following = next(((at[0] + a, at[1] + b) for a, b in steps if (at[0] + a, at[1] + b) in todo), None)
            if following is None:
                return path
            todo.discard(following)
            path.append(following)
            at = following

    paths = []
    while todo:
        start = todo.pop()
        path = extend(start)
        path = extend(start)[::-1] + [start] + path
        if len(path) > 5 * PITCH:
            paths.append(np.array(path, float))
    return paths


def even(path):
    smooth = nd.gaussian_filter1d(path, 1.6, axis=0, mode="nearest")
    length = np.r_[0, np.cumsum(np.hypot(*np.diff(smooth, axis=0).T))]
    at = np.arange(0, length[-1], 1.0)
    return np.c_[np.interp(at, length, smooth[:, 0]), np.interp(at, length, smooth[:, 1])]


def traits(line):
    paint = nd.binary_dilation(line, iterations=1)
    height, width = line.shape
    points, rows = [], []
    for path in walk(line):
        p = even(path)
        if len(p) < 60:
            continue
        tangent = np.gradient(nd.gaussian_filter1d(p, 1.2, axis=0), axis=0)
        angle = np.unwrap(np.arctan2(tangent[:, 0], tangent[:, 1]))
        half = 5
        turn = np.abs(np.r_[np.zeros(half), angle[2 * half:] - angle[:-2 * half], np.zeros(half)])
        peaks = (turn == nd.maximum_filter1d(turn, 9)) & (turn > 1.35)
        marks = np.flatnonzero(peaks)
        stroke = np.full(len(p), 6 * PITCH)
        change = np.zeros(len(p))
        lengths = np.diff(marks)
        for n in range(len(lengths)):
            stroke[marks[n]:marks[n + 1]] = lengths[n]
            if n:
                change[marks[n]:marks[n + 1]] = abs(lengths[n] - lengths[n - 1]) / PITCH
        bends = (turn > 0.35) & ~nd.binary_dilation(peaks, iterations=6)
        flat = turn < 0.3
        runs, count = nd.label(flat)
        sizes = np.r_[0, nd.sum(flat, runs, np.arange(1, count + 1))]
        straight = sizes[runs]
        normal = np.c_[-np.cos(angle), np.sin(angle)]
        gaps = []
        for side in (1, -1):
            gap = np.full(len(p), 3.0 * PITCH)
            for t in np.arange(3 * PITCH, 3.4, -1.0):
                y = np.clip((p[:, 0] + side * normal[:, 0] * t).round().astype(int), 0, height - 1)
                x = np.clip((p[:, 1] + side * normal[:, 1] * t).round().astype(int), 0, width - 1)
                gap[paint[y, x]] = t
            gaps.append(gap)
        near = np.minimum(*gaps)
        far = np.maximum(*gaps)
        points.append(p)
        rows.append(np.c_[turn, peaks, straight, near, far, stroke, change, bends, np.cos(2 * angle), np.sin(2 * angle)])
    return np.vstack(points), np.vstack(rows)


def describe(line, count, seed=0):
    points, rows = traits(line)
    away = nd.distance_transform_edt(~line)
    random = np.random.default_rng(seed)
    centres = points[random.choice(len(points), min(count, len(points)), replace=False)]
    out = []
    for centre in centres:
        inside = np.abs(points - centre).max(axis=1) < WINDOW
        r = rows[inside]
        turn, peak, straight, near, far, stroke, change, bend, c, s = r.T
        y, x = centre.astype(int)
        w = int(WINDOW)
        patch = away[max(0, y - w):y + w, max(0, x - w):x + w]
        packed = near[near < 2.9 * PITCH]
        packed = packed if len(packed) > 5 else np.array([3 * PITCH])
        tips = max(1, peak.sum())
        at_tips = turn[peak > 0]
        out.append([
            turn.mean(), np.percentile(turn, 90), peak.sum() / len(r) * PITCH, at_tips.mean() if len(at_tips) else 0,
            straight.mean() / PITCH, np.percentile(straight, 90) / PITCH, straight.max() / PITCH,
            *np.percentile(packed, [10, 50, 90]) / PITCH, packed.std() / PITCH,
            (near > 1.8 * PITCH).mean(), ((near < 1.6 * PITCH) & (far > 1.8 * PITCH)).mean(), (far < 1.6 * PITCH).mean(),
            stroke.mean() / PITCH, stroke.std() / PITCH, (stroke < PITCH).mean(), change.mean(),
            len(r) / patch.size * PITCH, np.percentile(patch[patch < 1.2 * PITCH], 90) / PITCH, bend.mean(), np.hypot(c.mean(), s.mean()),
        ])
    return centres, np.array(out)


def job(args):
    path, count = args
    centres, values = describe(np.load(path), count)
    return path, centres, values


def gather(paths, count):
    with ProcessPoolExecutor(3) as pool:
        return list(pool.map(job, [(p, count) for p in paths]))


def fresh():
    return ExtraTreesClassifier(500, min_samples_leaf=4, max_features=0.4, class_weight="balanced", n_jobs=3, random_state=1)


def halves(centres):
    return centres[:, 1] > np.median(centres[:, 1])


def compare(boxes, mine, folder):
    seen = {str(p): (c, v) for p, c, v in gather([*boxes, *mine], 260)}
    side = {p: halves(c) for p, (c, _) in seen.items()}
    verdicts = {p: np.zeros(len(c)) for p, (c, _) in seen.items()}
    for held in (True, False):
        rows = [(p in map(str, boxes), v[side[p] != held]) for p, (_, v) in seen.items()]
        x = np.vstack([v for _, v in rows])
        y = np.concatenate([np.full(len(v), his) for his, v in rows])
        model = fresh().fit(x, y)
        for p, (_, v) in seen.items():
            verdicts[p][side[p] == held] = model.predict_proba(v[side[p] == held])[:, 1]
    his = np.concatenate([verdicts[str(p)] for p in boxes])
    ours = np.concatenate([verdicts[str(p)] for p in mine])
    print("strict critic: separates his box from mine", round(roc_auc_score(np.r_[np.ones(len(his)), np.zeros(len(ours))], np.r_[his, ours]), 3), "(0.5 = cannot tell, 1 = always)")
    print("  his scans  ", " ".join(f"{verdicts[str(p)].mean():.2f}" for p in boxes))
    print("  mine       ", " ".join(f"{Path(p).stem[1:]}:{verdicts[str(p)].mean():.2f}" for p in mine))
    a, b = np.vstack([seen[str(p)][1] for p in boxes]), np.vstack([seen[str(p)][1] for p in mine])
    gap = (b.mean(0) - a.mean(0)) / np.sqrt((a.var(0) + b.var(0)) / 2 + 1e-9)
    print("  tells: " + ", ".join(f"{NAMES[n]} {a[:, n].mean():.2f}->{b[:, n].mean():.2f} ({gap[n]:+.1f})" for n in np.argsort(-np.abs(gap))[:10]))
    accuse(mine, seen, verdicts, folder)


def accuse(mine, seen, verdicts, folder):
    worst = []
    for p in map(str, mine):
        order, taken = np.argsort(verdicts[p]), []
        for n in order:
            at = seen[p][0][n]
            if all(np.abs(at - q).max() > 1.5 * WINDOW for q in taken):
                taken.append(at)
                worst.append((verdicts[p][n], p, at))
            if len(taken) == 3:
                break
    tiles = []
    for value, p, at in sorted(worst, key=lambda w: w[0])[:20]:
        sheet = render(np.pad(np.load(p), int(WINDOW)))
        y, x = at.astype(int)
        tile = sheet.crop((x, y, x + 2 * int(WINDOW), y + 2 * int(WINDOW))).resize((300, 300), Image.LANCZOS)
        ImageDraw.Draw(tile).text((4, 4), f"{Path(p).stem} {value:.2f}", fill=0)
        tiles.append(tile)
    sheet = Image.new("L", (5 * 306, 4 * 306), 160)
    for n, tile in enumerate(tiles):
        sheet.paste(tile, (n % 5 * 306, n // 5 * 306))
    sheet.save(folder)


if __name__ == "__main__":
    boxes = [Path("his") / f"{n}.npy" for n in ("box_F2DrdCnWAAgRKQD", "box_FpIfoeSX0AM0CQv", "box_HV53KoEXYAAh-HV", "ea2d214b06")]
    compare(boxes, sorted(Path(sys.argv[1]).glob("*.npy")), f"accused_{Path(sys.argv[1]).name}.png")
