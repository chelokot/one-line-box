import sys, random, json
from pathlib import Path
import numpy as np
from PIL import Image
from normalize import render
target, seed, *mine = sys.argv[1:]
random.seed(int(seed))
his = [("his", np.load("his/box_F2DrdCnWAAgRKQD.npy")), ("his-mirrored", np.load("his/box_FpIfoeSX0AM0CQv.npy")[:, ::-1])]
everyone = his + [(m, np.load(m)) for m in mine]
random.shuffle(everyone)
key = {}
for n, (name, line) in enumerate(everyone):
    label = "ABCDEFGH"[n]
    key[label] = name
    image = render(line)
    sheet = Image.new("L", (1500, 1500), 255)
    scale = min(1420 / image.width, 1420 / image.height)
    image = image.resize((int(image.width * scale), int(image.height * scale)), Image.LANCZOS)
    sheet.paste(image, ((1500 - image.width) // 2, (1500 - image.height) // 2))
    sheet.save(Path(target) / f"{label}.png")
Path(target + "-key.json").write_text(json.dumps(key))
