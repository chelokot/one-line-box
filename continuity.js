import { Worker, isMainThread, parentPort, workerData } from 'node:worker_threads'
import { EXTENT, PATHS } from './view.js'
import { fieldOf } from './contour.js'
import { sceneAt } from './box.js'

const THREADS = 10
const SURE = 0.9
const PATCH = 16

if (isMainThread) {
  const [name = 'turn', frames = '1000'] = process.argv.slice(2)
  const run = (thread) => new Promise((resolve) => new Worker(new URL(import.meta.url), { workerData: { name, frames: Number(frames), thread } }).on('message', resolve))
  const steps = (await Promise.all(Array.from({ length: THREADS }, (_, n) => run(n)))).flat()
  for (const [measure, meaning] of [['jumped', 'changed with nothing in between'], ['blinked', 'changed for a single frame and came back']]) {
    const areas = steps.map((step) => step[measure].area).sort((a, b) => a - b)
    const quantile = (part) => areas[Math.floor(part * (areas.length - 1))]
    console.log(`area that ${meaning}, per frame: mean ${(areas.reduce((sum, area) => sum + area) / areas.length).toFixed(0)}, median ${quantile(0.5)}, 90% ${quantile(0.9)}, 99% ${quantile(0.99)}, max ${quantile(1)}`)
    for (const step of steps.sort((p, q) => q[measure].area - p[measure].area).slice(0, 5)) console.log(`  ${step[measure].area} at frame ${step.frame}, mostly around ${step[measure].at}`)
  }
} else {
  const { name, frames, thread } = workerData
  const draw = (frame) => fieldOf(sceneAt(PATHS[name](frame / frames)), EXTENT, 1)
  const summary = ({ columns, values }, changed) => {
    const patches = new Map()
    let area = 0
    for (let n = 0; n < values.length; n++) if (changed(n)) {
      area++
      const patch = [n % columns, Math.floor(n / columns)].map((v) => (Math.floor(v / PATCH) + 0.5) * PATCH - EXTENT).join()
      patches.set(patch, (patches.get(patch) ?? 0) + 1)
    }
    return { area, at: [...patches].sort((p, q) => q[1] - p[1])[0]?.[0] }
  }
  const size = Math.ceil(frames / THREADS)
  const steps = []
  let [before, now] = [draw(thread * size - 1), draw(thread * size)]
  for (let frame = thread * size; frame < Math.min(frames, (thread + 1) * size); frame++) {
    const after = draw(frame + 1)
    const [a, b, c] = [before, now, after].map(({ values }) => values)
    const flipped = (from, to, n) => from[n] * to[n] < 0 && Math.min(Math.abs(from[n]), Math.abs(to[n])) > SURE
    steps.push({ frame, jumped: summary(now, (n) => flipped(a, b, n)), blinked: summary(now, (n) => flipped(a, b, n) && flipped(b, c, n)) })
    ;[before, now] = [now, after]
  }
  parentPort.postMessage(steps)
}
