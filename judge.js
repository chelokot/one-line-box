import { style } from './box.js'
import { clamp, segmentDistance } from './vector.js'

const AXES = [0, 1, 2]
const NAMES = 'xyz'
const NEAR = 7.5
const WINDOW = 12
const BAND = 26

const boxOf = (m, s) => {
  const eye = [m[6], m[7], m[8]]
  const at = (c) => {
    const v = c.map((t, i) => t * s.half[i])
    const zoom = s.camera / (s.camera - eye[0] * v[0] - eye[1] * v[1] - eye[2] * v[2])
    return [(m[0] * v[0] + m[1] * v[1] + m[2] * v[2]) * zoom, (m[3] * v[0] + m[4] * v[1] + m[5] * v[2]) * zoom]
  }
  const seen = (i, side) => side * eye[i] * s.camera > s.half[i]
  const edges = AXES.flatMap((i) => {
    const [j, k] = [(i + 1) % 3, (i + 2) % 3]
    return [1, -1].flatMap((tj) => [1, -1].map((tk) => {
      const end = (t) => { const c = [0, 0, 0]; c[i] = t; c[j] = tj; c[k] = tk; return at(c) }
      const count = seen(j, tj) + seen(k, tk)
      return { name: `${NAMES[i]}${tj > 0 ? '+' : '-'}${tk > 0 ? '+' : '-'}`, kind: ['back', 'rim', 'front'][count], a: end(-1), b: end(1) }
    }))
  })
  const corners = [1, -1].flatMap((x) => [1, -1].flatMap((y) => [1, -1].map((z) => ({ name: [x, y, z].map((t) => (t > 0 ? '+' : '-')).join(''), point: at([x, y, z]) }))))
  return { edges, corners }
}

export const judge = (matrix, line, s = style) => {
  const { edges, corners } = boxOf(matrix, s)
  const cells = new Map()
  line.forEach((p, n) => {
    const q = line[(n + 1) % line.length]
    const key = Math.floor(p[0] / 16) * 4096 + Math.floor(p[1] / 16)
    if (!cells.has(key)) cells.set(key, [])
    cells.get(key).push([p[0], p[1], Math.hypot(q[0] - p[0], q[1] - p[1])])
  })
  const around = function* ([x, y], reach) {
    for (let i = Math.floor((x - reach) / 16); i <= Math.floor((x + reach) / 16); i++)
      for (let j = Math.floor((y - reach) / 16); j <= Math.floor((y + reach) / 16); j++) yield* cells.get(i * 4096 + j) ?? []
  }
  const fronts = edges.filter(({ kind }) => kind === 'front')
  const hidden = ([x, y]) => fronts.some(({ a, b }) => segmentDistance(x, y, ...a, ...b) < 42)
  const missing = []
  let thinnest = 1
  for (const { name, kind, a, b } of edges) {
    const length = Math.hypot(b[0] - a[0], b[1] - a[1])
    if (length < 30) continue
    const u = [(b[0] - a[0]) / length, (b[1] - a[1]) / length]
    let shown = 0
    let total = 0
    for (let t = 6; t < length - 5; t += 6) {
      const p = [a[0] + u[0] * t, a[1] + u[1] * t]
      if (kind === 'back' && hidden(p)) continue
      let ink = 0
      for (const [x, y, d] of around(p, WINDOW + NEAR)) {
        const along = (x - p[0]) * u[0] + (y - p[1]) * u[1]
        const across = (y - p[1]) * u[0] - (x - p[0]) * u[1]
        if (Math.abs(along) < WINDOW && Math.abs(across) < NEAR) ink += d
      }
      total++
      if (ink > 1.6 * WINDOW) shown++
    }
    if (total < 4) continue
    const coverage = shown / total
    thinnest = Math.min(thinnest, coverage)
    if (coverage < 0.8) missing.push(`${kind} ${name} ${Math.round(coverage * 100)}%`)
  }
  const hollow = []
  let emptiest = 1
  for (const { name, point } of corners) {
    const meeting = edges.filter(({ a, b }) => Math.min(Math.hypot(a[0] - point[0], a[1] - point[1]), Math.hypot(b[0] - point[0], b[1] - point[1])) < 1e-6)
    if (meeting.every(({ kind }) => kind === 'back') && hidden(point)) continue
    let ink = 0
    let room = 0
    for (const [x, y, d] of around(point, BAND)) if (Math.hypot(x - point[0], y - point[1]) < BAND) ink += d
    for (let x = -BAND; x <= BAND; x += 4) for (let y = -BAND; y <= BAND; y += 4) {
      if (Math.hypot(x, y) > BAND) continue
      const reach = Math.min(...meeting.map(({ a, b, kind }) => segmentDistance(point[0] + x, point[1] + y, ...a, ...b) - (kind === 'rim' ? 0 : 4)))
      if (reach < 18) room += 16
    }
    const inside = meeting.some(({ kind }) => kind === 'rim') ? 0.45 : 1
    const fill = clamp((ink * 5.25) / (room * inside), 0, 1)
    emptiest = Math.min(emptiest, fill)
    if (fill < 0.5) hollow.push(`${name} ${Math.round(fill * 100)}%`)
  }
  let bare = 0
  let from = 0
  const turn = (n) => {
    const [p, q, r] = [line[n % line.length], line[(n + 8) % line.length], line[(n + 16) % line.length]]
    return Math.abs(Math.atan2((q[0] - p[0]) * (r[1] - q[1]) - (q[1] - p[1]) * (r[0] - q[0]), (q[0] - p[0]) * (r[0] - q[0]) + (q[1] - p[1]) * (r[1] - q[1])))
  }
  for (let n = 0; n < line.length; n++) if (turn(n) > 0.5) from = n; else bare = Math.max(bare, (n - from) * 0.8)
  return { coverage: thinnest, missing, fill: emptiest, hollow, bare }
}
