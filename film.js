import { Worker, isMainThread, parentPort, workerData } from 'node:worker_threads'
import { availableParallelism } from 'node:os'
import { loopsAt, inked, PATHS, EXTENT } from './view.js'
import { createImage, strokeLoop, encoder } from './raster.js'

const [output, name = 'tumble', seconds = '12', fps = '30', size = '1080'] = process.argv.slice(2)
if (isMainThread && process.argv[1].endsWith("film.js")) {
  const total = Math.round(Number(seconds) * Number(fps))
  const file = encoder(Number(size), Number(fps), output, ['-c:v', 'libopenh264', '-b:v', '9M', '-pix_fmt', 'yuv420p', '-movflags', '+faststart'])
  const done = new Map()
  let next = 0
  let written = 0
  let broken = 0
  const lengths = []
  await Promise.all(Array.from({ length: Math.min(12, availableParallelism()) }, () => new Promise((resolve) => {
    const worker = new Worker(new URL(import.meta.url), { argv: process.argv.slice(2), workerData: { total } })
    const feed = () => (next < total ? worker.postMessage(next++) : (worker.terminate(), resolve()))
    worker.on('message', async ({ frame, data, loops, length }) => {
      lengths[frame] = length
      if (loops > 1) broken++
      done.set(frame, data)
      while (done.has(written)) { const image = { data: Buffer.from(done.get(written)) }; done.delete(written++); await file.write(image) }
      feed()
    })
    feed()
  })))
  await file.close()
  const changes = lengths.map((length, n) => [Math.abs(length / lengths[(n + 1) % total] - 1), n]).sort((a, b) => b[0] - a[0])
  console.log(`${total} frames, ${broken} with more than one line; largest changes of length between frames: ${changes.slice(0, 5).map(([change, n]) => `${(100 * change).toFixed(1)}% at ${n}`).join(', ')}`)
} else if (!isMainThread) {
  parentPort.on('message', (frame) => {
    const cell = Number(size)
    const loops = loopsAt(PATHS[name](frame / workerData.total))
    const image = createImage(cell, [253, 252, 249])
    const scale = cell / (2 * EXTENT * 0.92)
    for (const loop of loops) strokeLoop(image, inked(loop), scale, 0.78 * scale, undefined, [cell / 2, cell / 2])
    parentPort.postMessage({ frame, data: image.data, loops: loops.length, length: loops.reduce((sum, loop) => sum + loop.length, 0) })
  })
}
