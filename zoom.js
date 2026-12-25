import { drawFrame } from './frame.js'
import { createImage, strokeLoop, encoder } from './raster.js'
import { rotation, compose } from './vector.js'
const [, , output, view, x, y, zoom] = process.argv
const [yaw, pitch, roll] = view.split(',').map(Number), degrees = Math.PI / 180, scale = Number(zoom)
const R = compose(rotation([0, 0, 1], roll * degrees), compose(rotation([1, 0, 0], pitch * degrees), rotation([0, 1, 0], yaw * degrees)))
const { loops, strokes } = drawFrame(R)
const image = createImage(1000)
const offset = [500 - x * scale, 500 - y * scale]
for (const s of strokes) strokeLoop(image, [[s[0], s[1]], [s[2], s[3]]], scale, 1.5, () => [90, 150, 255], offset)
loops.forEach((loop, j) => strokeLoop(image, loop, scale, 1.6, j ? () => [255, 0, 0] : undefined, offset))
const e = encoder(1000, 1, output); await e.write(image); await e.close()
