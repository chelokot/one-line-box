import sys
from pathlib import Path

import numpy as np
from sklearn.metrics import roc_auc_score

from critic import fresh, gather, halves

BOXES = [Path("his") / f"{n}.npy" for n in ("box_F2DrdCnWAAgRKQD", "box_FpIfoeSX0AM0CQv", "box_HV53KoEXYAAh-HV", "ea2d214b06")]

if __name__ == "__main__":
    others = [p for p in sorted(Path("his").glob("*.npy")) if p not in BOXES]
    groups = {**{f"his {p.stem}": [p] for p in others}, **{f"MINE {folder}": sorted(Path(folder).glob("*.npy")) for folder in sys.argv[1:]}}
    values = {str(p): (halves(c), v) for p, c, v in gather([*BOXES, *others, *(p for f in sys.argv[1:] for p in Path(f).glob("*.npy"))], 160)}

    def separation(group):
        scores = []
        for held in (True, False):
            pick = lambda paths, train: np.vstack([values[str(p)][1][(values[str(p)][0] != held) == train] for p in paths])
            box, rival = pick(BOXES, True), pick(group, True)
            model = fresh().set_params(n_estimators=200).fit(np.vstack([box, rival]), np.r_[np.ones(len(box)), np.zeros(len(rival))])
            box, rival = pick(BOXES, False), pick(group, False)
            scores.append(roc_auc_score(np.r_[np.ones(len(box)), np.zeros(len(rival))], model.predict_proba(np.vstack([box, rival]))[:, 1]))
        return np.mean(scores)

    for value, name in sorted((separation(group), name) for name, group in groups.items()):
        print(f"{value:.3f} {name}")
