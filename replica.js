import { buildThread, resample, smooth, relax, style, intersections, intersectionSpots } from './thread.js'
import { originalBeams } from './original.js'
import { createImage, strokeLoop, encoder } from './raster.js'
const { loop, crossings, pieces, cost, mask } = buildThread(originalBeams())
console.log('pieces', pieces.length, 'cost', cost.toFixed(), 'crossings', crossings.length, 'mask', mask.toString(2), 'corners', loop.length)
const step = 0.7
let line = resample(loop, step)
line = smooth(line, style.smoothing, step)
line = relax(line, { distance: 4.4, iterations: 90, hold: 0.03, bend: 0.06, step })
console.log('self-intersections', intersections(resample(loop, step)), '->', intersections(line), intersectionSpots(line))
const image = createImage(1080, [254, 254, 254])
const scale = 2.1
strokeLoop(image, line, scale, 1.55, undefined, [-90 * scale + 5, -245 * scale + 60])
const e = encoder(1080, 1, process.argv[2]); await e.write(image); await e.close()
