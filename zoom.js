import { loopsAt, inked, fromEye } from './view.js'
import { createImage, strokeLoop, encoder } from './raster.js'
const [output, columns, size, ...views] = process.argv.slice(2)
const n = Number(columns)
const cell = Number(size)
const tiles = views.map((view) => {
  const [eye, zoom] = view.split('@')
  const e = eye.split(',').map(Number)
  const loops = loopsAt(fromEye(e.map((v) => v / Math.hypot(...e))))
  const centre = loops.length > 1 ? loops[1][0] : [0, 0]
  const span = Number(zoom ?? 160)
  const image = createImage(cell, [254, 254, 254])
  const scale = cell / span
  const c = span > 400 ? [0, 0] : centre
  loops.forEach((loop, i) => strokeLoop(image, inked(loop), scale, 0.7 * scale, () => (i ? [230, 30, 30] : [20, 20, 24]), [cell / 2 - c[0] * scale, cell / 2 - c[1] * scale]))
  console.log(view, loops.map((l) => `${l.length}@${l[0].map(Math.round)}`).slice(0, 8).join(' '))
  return image
})
const sheet = createImage(n * cell, [254, 254, 254])
tiles.forEach(({ data }, t) => { for (let y = 0; y < cell; y++) data.copy(sheet.data, ((Math.floor(t / n) * cell + y) * n * cell + (t % n) * cell) * 3, y * cell * 3, (y + 1) * cell * 3) })
const e = encoder(n * cell, 1, output); await e.write(sheet); await e.close()
