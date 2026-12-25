import sys
from pathlib import Path

import numpy as np
from sklearn.metrics import roc_auc_score

from critic import fresh, gather
from yardstick import BOXES

if __name__ == "__main__":
    others = [p for p in sorted(Path("his").glob("*.npy")) if p not in BOXES]
    for folder in sys.argv[1:]:
        mine = sorted(Path(folder).glob("*.npy"))
        values = {str(p): v for p, _, v in gather([*BOXES, *others, *mine], 200)}
        stack = lambda paths: np.vstack([values[str(p)] for p in paths])
        verdicts = {}
        for fold in (0, 1):
            train, test = [p for n, p in enumerate(mine) if n % 2 != fold], [p for n, p in enumerate(mine) if n % 2 == fold]
            x, y = np.vstack([stack(others), stack(train)]), np.r_[np.ones(200 * len(others)), np.zeros(200 * len(train))]
            model = fresh().set_params(n_estimators=300).fit(x[: len(y)], y[: len(x)])
            for p in test:
                verdicts[str(p)] = model.predict_proba(values[str(p)])[:, 1]
            for p in BOXES:
                verdicts[str(p)] = verdicts.get(str(p), 0) + model.predict_proba(values[str(p)])[:, 1] / 2
        his, ours = (np.concatenate([verdicts[str(p)] for p in paths]) for paths in (BOXES, mine))
        print(folder, "AUC", round(roc_auc_score(np.r_[np.ones(len(his)), np.zeros(len(ours))], np.r_[his, ours]), 3))
        print("  his box", " ".join(f"{verdicts[str(p)].mean():.2f}" for p in BOXES), "| mine", " ".join(f"{p.stem[1:]}:{verdicts[str(p)].mean():.2f}" for p in mine))
