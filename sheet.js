import { loopsAt, inked, orient, EXTENT } from './view.js'
import { createImage, strokeLoop, encoder } from './raster.js'
const [output, columns, size, ...views] = process.argv.slice(2)
const n = Number(columns)
const cell = Number(size)
const image = createImage(n * cell, [254, 254, 254])
views.forEach((view, index) => {
  const [yaw, pitch, roll = 0] = view.split(',').map((v) => (Number(v) * Math.PI) / 180)
  const start = performance.now()
  const loops = loopsAt(orient(yaw, pitch, roll))
  console.log(view, 'loops', loops.map((l) => l.length).join(' '), Math.round(performance.now() - start), 'ms')
  const scale = cell / (2 * EXTENT)
  const offset = [((index % n) + 0.5) * cell, (Math.floor(index / n) + 0.5) * cell]
  loops.forEach((loop, i) => strokeLoop(image, inked(loop), scale, 0.75 * scale, () => (i ? [230, 30, 30] : [20, 20, 24]), offset))
})
const e = encoder(n * cell, 1, output); await e.write(image); await e.close()
