import sys
from pathlib import Path

import numpy as np
from PIL import Image
from scipy import ndimage as nd
from skimage.filters import threshold_sauvola
from skimage.measure import label, regionprops
from skimage.morphology import skeletonize

PITCH = 12.0
PEN = 1.15


def ink_of(path, longest=2600):
    image = Image.open(path).convert("RGB")
    pixels = np.asarray(image, dtype=np.float32)
    background = np.median(pixels.reshape(-1, 3), axis=0)
    away = np.linalg.norm(pixels - nd.gaussian_filter(pixels, (40, 40, 0)), axis=2)
    gray = np.asarray(image.convert("L"), dtype=np.float32)
    dark = gray if background.mean() > 110 else 255 - gray
    scale = min(3.0, longest / max(gray.shape))
    dark = np.asarray(Image.fromarray(dark).resize((int(gray.shape[1] * scale), int(gray.shape[0] * scale)), Image.LANCZOS))
    level = threshold_sauvola(dark, window_size=61, k=0.12, r=128)
    ink = (dark < level) & (dark < np.percentile(dark, 60) - 18)
    return ink


def largest_parts(ink, share=0.06):
    parts = label(ink, connectivity=2)
    regions = sorted(regionprops(parts), key=lambda r: -r.area)
    keep = [r.label for r in regions if r.area > share * regions[0].area]
    return np.isin(parts, keep)


def pitch_of(bone):
    away = nd.distance_transform_edt(~bone)
    ridge = (away == nd.maximum_filter(away, 5)) & (away > 1.5)
    values = away[ridge]
    near = values[values < 6 * np.median(values)]
    return 2 * np.median(near)


def redraw(bone, scale):
    rows, columns = np.nonzero(bone)
    height, width = (np.array(bone.shape) * scale).astype(int) + 40
    canvas = np.zeros((height, width), bool)
    canvas[np.clip((rows * scale + 20).astype(int), 0, height - 1), np.clip((columns * scale + 20).astype(int), 0, width - 1)] = True
    big = nd.zoom(bone.astype(np.float32), scale, order=1) if scale > 1 else None
    if big is not None:
        thin = skeletonize(big > 0.35)
        canvas = np.zeros((height, width), bool)
        canvas[20:20 + thin.shape[0], 20:20 + thin.shape[1]] = thin
    else:
        canvas = skeletonize(nd.binary_closing(canvas, iterations=1))
    return canvas


def prune(bone, length=5):
    kernel = np.ones((3, 3), int)
    pruned = bone.copy()
    for _ in range(length):
        ends = pruned & (nd.convolve(pruned.astype(int), kernel, mode="constant") == 2)
        if not ends.any():
            break
        pruned &= ~ends
    return pruned


def normalize(path):
    ink = largest_parts(ink_of(path))
    bone = prune(skeletonize(ink), 6)
    bone = largest_parts(bone)
    scale = PITCH / pitch_of(bone)
    line = redraw(bone, scale)
    rows, columns = np.nonzero(line)
    return line[max(0, rows.min() - 20):rows.max() + 20, max(0, columns.min() - 20):columns.max() + 20]


def render(line, zoom=1):
    away = nd.distance_transform_edt(~line)
    return Image.fromarray((255 * np.clip(away - PEN + 0.5, 0, 1)).astype(np.uint8)).filter(__import__("PIL.ImageFilter", fromlist=["x"]).GaussianBlur(0.6))


if __name__ == "__main__":
    target = Path(sys.argv[1])
    target.mkdir(exist_ok=True)
    from concurrent.futures import ProcessPoolExecutor

    def work(path):
        line = normalize(path)
        np.save(target / f"{Path(path).stem}.npy", line)
        render(line).save(target / f"{Path(path).stem}.png")
        return f"{Path(path).stem} {line.shape} {int(line.sum())}"

    import multiprocessing
    with ProcessPoolExecutor(6, mp_context=multiprocessing.get_context("fork")) as pool:
        print("\n".join(pool.map(work, sys.argv[2:])))
