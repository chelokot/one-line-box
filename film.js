import { Worker, isMainThread, parentPort, workerData } from 'node:worker_threads'
import { availableParallelism } from 'node:os'
import { loopsAt, inked, EXTENT } from './view.js'
import { compose, rotation } from './vector.js'
import { createImage, strokeLoop, encoder } from './raster.js'

export const PATHS = {
  tumble: (t) => compose(rotation([1, 0, 0], 0.5 + 0.32 * Math.sin(2 * Math.PI * t)), compose(rotation([0, 0, 1], 0.2 * Math.sin(2 * Math.PI * t + 1)), rotation([0, 1, 0], 2 * Math.PI * t + 0.6))),
  roll: (t) => compose(rotation([0.35, 1, 0.3], 2 * Math.PI * t), compose(rotation([1, 0, 0], 0.55), rotation([0, 1, 0], 0.6))),
}
const [output, name = 'tumble', seconds = '12', fps = '30', size = '1080'] = process.argv.slice(2)
if (isMainThread && process.argv[1].endsWith("film.js")) {
  const total = Number(seconds) * Number(fps)
  const file = encoder(Number(size), Number(fps), output, ['-c:v', 'libopenh264', '-b:v', '9M', '-pix_fmt', 'yuv420p', '-movflags', '+faststart'])
  const done = new Map()
  let next = 0
  let written = 0
  let broken = 0
  await Promise.all(Array.from({ length: Math.min(12, availableParallelism()) }, () => new Promise((resolve) => {
    const worker = new Worker(new URL(import.meta.url), { argv: process.argv.slice(2), workerData: { total } })
    const feed = () => (next < total ? worker.postMessage(next++) : (worker.terminate(), resolve()))
    worker.on('message', async ({ frame, data, loops }) => {
      if (loops > 1) broken++
      done.set(frame, data)
      while (done.has(written)) { const image = { data: Buffer.from(done.get(written)) }; done.delete(written++); await file.write(image) }
      feed()
    })
    feed()
  })))
  await file.close()
  console.log(`${total} frames, ${broken} with more than one line`)
} else if (!isMainThread) {
  parentPort.on('message', (frame) => {
    const cell = Number(size)
    const loops = loopsAt(PATHS[name](frame / workerData.total))
    const image = createImage(cell, [253, 252, 249])
    const scale = cell / (2 * EXTENT * 0.92)
    for (const loop of loops) strokeLoop(image, inked(loop), scale, 0.78 * scale, undefined, [cell / 2, cell / 2])
    parentPort.postMessage({ frame, data: image.data, loops: loops.length })
  })
}
