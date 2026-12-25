import { Worker, isMainThread, parentPort, workerData } from 'node:worker_threads'
import { loopsAt, fromEye } from './view.js'
import { sceneAt } from './box.js'

const random = (seed) => { let a = seed; return () => { a = (a + 0x6d2b79f5) | 0; let t = Math.imul(a ^ (a >>> 15), 1 | a); t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t; return ((t ^ (t >>> 14)) >>> 0) / 4294967296 } }
if (isMainThread) {
  const total = Number(process.argv[2] ?? 600)
  const threads = 12
  const bad = (await Promise.all(Array.from({ length: threads }, (_, n) => new Promise((resolve) => new Worker(new URL(import.meta.url), { workerData: { n, threads, total } }).on('message', resolve))))).flat()
  console.log(`${bad.length} of ${total} views with more than one loop`)
  for (const b of bad.sort((p, q) => q.size - p.size).slice(0, 14)) console.log(b.eye, 'loops', b.count, 'largest extra', b.size, 'at', b.at, 'open', b.open, 'lean', b.lean)
} else {
  const { n, threads, total } = workerData
  const bad = []
  const next = random(7)
  for (let q = 0; q < total; q++) {
    const z = next() * 2 - 1
    const t = next() * Math.PI * 2
    if (q % threads !== n) continue
    const w = Math.sqrt(1 - z * z)
    const eye = [w * Math.cos(t), w * Math.sin(t), z]
    const m = fromEye(eye)
    const loops = loopsAt(m)
    if (loops.length === 1) continue
    const { open, lean } = sceneAt(m)
    const round = (v) => v.map((a) => a.toFixed(3)).join()
    bad.push({ eye: round(eye), count: loops.length, size: loops[1].length, at: loops[1][0].map(Math.round).join(), open: round(open), lean: round(lean) })
  }
  parentPort.postMessage(bad)
}
