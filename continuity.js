import { Worker, isMainThread, parentPort, workerData } from 'node:worker_threads'
import { EXTENT, PATHS, whole } from './view.js'
import { fieldOf, trace } from './contour.js'
import { sceneAt } from './box.js'
import { segmentDistance } from './vector.js'

const CELL = 8
const THREADS = 10
const FAST = 6
const JUMP = 2
const INSTANT = 2e-7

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
const spread = (line, other) => line.filter((_, n) => n % 4 === 0).map((p) => [away(p, other), p])
const difference = (a, b) => [...spread(a.line, b), ...spread(b.line, a)].reduce((p, q) => (q[0] > p[0] ? q : p))

const culprits = (a, b, [x, y]) => {
  const near = (scene) => scene.capsules.filter(([ax, ay, bx, by, radius]) => segmentDistance(x, y, ax, ay, bx, by) < radius + 14)
  const unmatched = (list, other) => list.filter((c) => !other.some((d) => c.slice(0, 5).every((v, n) => Math.abs(v - d[n]) < 0.3)))
  const [p, q] = [near(a), near(b)]
  const names = (list) => Object.entries(Object.groupBy(list, (c) => c[6])).map(([name, group]) => `${name} x${group.length}`).join(', ')
  return `${names(unmatched(p, q)) || '-'} => ${names(unmatched(q, p)) || '-'}`
}

if (isMainThread) {
  const [name = 'tumble', frames = '360', parts = '1', part = '0'] = process.argv.slice(2)
  const begun = performance.now()
  const run = (thread) => new Promise((resolve) => new Worker(new URL(import.meta.url), { workerData: { name, frames: Number(frames), thread, parts: Number(parts), part: Number(part) } }).on('message', resolve))
  const steps = (await Promise.all(Array.from({ length: THREADS }, (_, n) => run(n)))).flat()
  const typical = steps.map(({ middle }) => middle).sort((a, b) => a - b)
  const farthest = steps.map(({ travel }) => travel).sort((a, b) => a - b)
  const tears = steps.filter(({ jump }) => jump > JUMP)
  console.log(`${steps.length} steps of ${(360 / Number(frames)).toFixed(2)}°, ${((performance.now() - begun) / 1000).toFixed(0)} s`)
  console.log(`line moves per step: median point ${typical[typical.length >> 1].toFixed(2)}, farthest point median ${farthest[farthest.length >> 1].toFixed(2)}, 90% ${farthest[Math.floor(farthest.length * 0.9)].toFixed(2)}, max ${farthest.at(-1).toFixed(1)} (box is about 500 wide)`)
  console.log(`jumps over ${JUMP}: ${tears.length}; frames with more than one line: ${steps.filter(({ loops }) => loops > 1).length}`)
  for (const { jump, t, at, cause } of tears.sort((a, b) => b.jump - a.jump).slice(0, 25)) console.log(jump.toFixed(1), 't', t.toFixed(8), 'at', at.map(Math.round).join(), cause)
} else {
  const { name, frames, thread, parts, part } = workerData
  const draw = (t) => {
    const scene = sceneAt(PATHS[name](t))
    const loops = whole(trace(fieldOf(scene, EXTENT, 1)))
    return { t, scene, loops: loops.length, line: loops[0], cells: cellsOf(loops[0]) }
  }
  const out = []
  for (let n = part * THREADS + thread; n < frames; n += parts * THREADS) {
    let [a, b] = [draw(n / frames), draw((n + 1) / frames)]
    const { loops } = a
    const middle = spread(a.line, b).map(([d]) => d).sort((p, q) => p - q)
    let [jump, at] = difference(a, b)
    const travel = jump
    while (travel > FAST && jump > JUMP && b.t - a.t > INSTANT) {
      const half = draw((a.t + b.t) / 2)
      const [first, second] = [difference(a, half), difference(half, b)]
      ;[a, b, jump, at] = first[0] > second[0] ? [a, half, ...first] : [half, b, ...second]
    }
    const torn = travel > FAST && jump > JUMP
    out.push({ travel, loops, middle: middle[middle.length >> 1], jump: torn ? jump : 0, t: b.t, at, cause: torn ? culprits(a.scene, b.scene, at) : '' })
  }
  parentPort.postMessage(out)
}
