import { Worker, isMainThread, parentPort, workerData } from 'node:worker_threads'
import { EXTENT } from './view.js'
import { fieldOf, trace } from './contour.js'
import { sceneAt } from './box.js'
import { segmentDistance } from './vector.js'

const CELL = 8
const cellsOf = (loop) => {
  const cells = new Map()
  loop.forEach(([x, y], n) => {
    const key = Math.floor(x / CELL) * 1024 + Math.floor(y / CELL)
    if (!cells.has(key)) cells.set(key, [])
    cells.get(key).push(n)
  })
  return cells
}
const away = ([x, y], { line, cells }) => {
  const [i, j] = [Math.floor(x / CELL), Math.floor(y / CELL)]
  let best = Infinity
  for (let ring = 0; best > (ring - 1) * CELL && ring < 80; ring++) for (let p = -ring; p <= ring; p++) for (let q = -ring; q <= ring; q += Math.abs(p) === ring || ring === 0 ? 1 : 2 * ring)
    for (const n of cells.get((i + p) * 1024 + j + q) ?? []) best = Math.min(best, segmentDistance(x, y, ...line[n], ...line[(n + 1) % line.length]))
  return best
}
const farthest = (line, other) => {
  let worst = [0, null]
  for (let n = 0; n < line.length; n += 3) {
    const distance = away(line[n], other)
    if (distance > worst[0]) worst = [distance, line[n]]
  }
  return worst
}
export const difference = (a, b) => {
  const forward = farthest(a.line, b)
  const backward = farthest(b.line, a)
  return forward[0] > backward[0] ? forward : backward
}
const normal = (v) => { const n = Math.hypot(...v); return v.map((a) => a / n) }
const circle = (axis) => {
  const n = normal(axis)
  const u = normal(Math.abs(n[0]) < 0.9 ? [0, n[2], -n[1]] : [-n[2], 0, n[0]])
  const v = [n[1] * u[2] - n[2] * u[1], n[2] * u[0] - n[0] * u[2], n[0] * u[1] - n[1] * u[0]]
  return (t) => u.map((a, i) => a * Math.cos(t) + v[i] * Math.sin(t))
}
const frameAt = (eye, axis) => {
  const n = normal(axis)
  const a = [n[1] * eye[2] - n[2] * eye[1], n[2] * eye[0] - n[0] * eye[2], n[0] * eye[1] - n[1] * eye[0]]
  return [...a, ...n, ...eye]
}
const suspects = (a, b, [x, y]) => {
  const near = (scene) => scene.capsules.filter(([ax, ay, bx, by, radius]) => segmentDistance(x, y, ax, ay, bx, by) < radius + 14)
  const unmatched = (list, other) => list.filter((c) => !other.some((d) => Math.abs(c[0] - d[0]) + Math.abs(c[1] - d[1]) + Math.abs(c[2] - d[2]) + Math.abs(c[3] - d[3]) < 1 && Math.abs(c[4] - d[4]) < 0.3))
  const [p, q] = [near(a), near(b)]
  const names = (list) => Object.entries(Object.groupBy(list, (c) => c[6])).map(([name, group]) => `${name} x${group.length}`).join(', ')
  const lost = names(unmatched(p, q))
  const gained = names(unmatched(q, p))
  return lost || gained ? `${lost || '-'} => ${gained || '-'}` : 'outline'
}
const drawingAt = (eye, axis) => {
  const matrix = frameAt(eye, axis)
  const loops = trace(fieldOf(sceneAt(matrix), EXTENT, 1))
  return { matrix, loops, line: loops[0], cells: cellsOf(loops[0]) }
}
if (isMainThread) {
  const axes = [[0.3, 0.9, 0.2], [0.8, 0.35, -0.5], [-0.4, 0.3, 0.85], [0.6, -0.7, 0.45], [0.15, 0.5, -0.9], [1, 0.2, 0.33]]
  const steps = Number(process.argv[2] ?? 360)
  const results = (await Promise.all(axes.map((axis) => new Promise((resolve) => new Worker(new URL(import.meta.url), { workerData: { axis, steps, threshold: Number(process.argv[4] ?? 6) } }).on('message', resolve))))).flat()
  results.sort((a, b) => b.jump - a.jump)
  const jumps = results.map(({ jump }) => jump)
  const sorted = [...jumps].sort((a, b) => b - a)
  const torn = results.filter(({ jump, travel }) => jump > 1 && travel > Number(process.argv[4] ?? 6))
  console.log(`${results.length} steps of ${(180 / steps).toFixed(2)}°: tears ${torn.length}, broken ${results.filter(({ loops }) => loops > 1).length}, movement at 99% ${results.map(({ travel }) => travel).sort((a, b) => b - a)[Math.floor(results.length / 100)].toFixed(1)}`)
  for (const r of torn.slice(0, Number(process.argv[3] ?? 12))) console.log(r.jump.toFixed(2), r.eye, 'at', r.at, 'open', r.open, 'lean', r.lean, r.cause)
} else {
  const { axis, steps, threshold } = workerData
  const eyeAt = circle(axis)
  const out = []
  const draw = (t) => ({ t, ...drawingAt(eyeAt(t), axis) })
  const round = (v) => v.map((a) => a.toFixed(3)).join()
  let previous = draw(0)
  for (let n = 1; n <= steps; n++) {
    const current = draw((n / steps) * Math.PI)
    let [a, b] = [previous, current]
    let [jump, at] = difference(a, b)
    const travel = jump
    while (travel > threshold && jump > 1 && b.t - a.t > 1e-5) {
      const middle = draw((a.t + b.t) / 2)
      const [first, second] = [difference(a, middle), difference(middle, b)]
      ;[a, b, jump, at] = first[0] > second[0] ? [a, middle, ...first] : [middle, b, ...second]
    }
    const { open, lean } = sceneAt(b.matrix)
    out.push({ travel, jump, at: at?.map(Math.round).join(), eye: eyeAt(b.t).map((v) => v.toFixed(4)).join(), cause: jump > 1 && travel > threshold ? suspects(sceneAt(a.matrix), sceneAt(b.matrix), at) : '', open: round(open), lean: round(lean), loops: current.loops.length })
    previous = current
  }
  parentPort.postMessage(out)
}
