import { drawFrame } from './frame.js'
import { createImage, strokeLoop, encoder, hue } from './raster.js'
import { rotation, compose } from './vector.js'
const [, , output, size, columns, ...views] = process.argv
const tile = Number(size), n = Number(columns)
const image = createImage(tile * n)
const degrees = Math.PI / 180
views.forEach((view, i) => {
  const [yaw, pitch, roll] = view.split(',').map(Number)
  const R = compose(rotation([0, 0, 1], roll * degrees), compose(rotation([1, 0, 0], pitch * degrees), rotation([0, 1, 0], yaw * degrees)))
  try {
    const t = performance.now()
    const { loops } = drawFrame(R)
    console.log(view, loops.length, loops.map((l) => l.length).slice(0, 8).join(), (performance.now() - t).toFixed() + 'ms')
    loops.forEach((loop, j) => strokeLoop(image, loop, tile / 1080, Math.max(0.7, 1.4 * tile / 1080), j ? () => [255, 0, 0] : undefined, [(i % n) * tile, Math.floor(i / n) * tile]))
  } catch (error) { console.log(view, error.stack.split('\n').slice(0, 3).join(' ')) }
})
const e = encoder(tile * n, 1, output); await e.write(image); await e.close()
