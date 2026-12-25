const half = [1.3, 0.62, 0.95]
const EDGES = []
for (let axis = 0; axis < 3; axis++) for (const sb of [1, -1]) for (const sk of [1, -1]) EDGES.push({ axis, b: (axis + 1) % 3, k: (axis + 2) % 3, sb, sk })
const point = (e, s) => { const x = [0, 0, 0]; x[e.axis] = s * half[e.axis]; x[e.b] = e.sb * half[e.b]; x[e.k] = e.sk * half[e.k]; return x }
const sub = (a, b) => a.map((v, i) => v - b[i])
const cross = (a, b) => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
const dot = (a, b) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
const segments = EDGES.map((e) => [point(e, -1), point(e, 1)])
const share = (i, j) => segments[i].some((p) => segments[j].some((q) => dot(sub(p, q), sub(p, q)) < 1e-12))
const crossings = (eye) => {
  const view = eye.map((v) => -v), n = Math.hypot(...view), f = view.map((v) => v / n)
  const u0 = cross(f, Math.abs(f[0]) < 0.9 ? [1, 0, 0] : [0, 1, 0]), un = Math.hypot(...u0), u = u0.map((v) => v / un), w = cross(f, u)
  const project = (p) => { const d = sub(p, eye), z = dot(d, f); return [dot(d, u) / z, dot(d, w) / z] }
  const flat = segments.map(([a, b]) => [project(a), project(b)])
  const side = (a, b, c) => (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
  const out = []
  for (let i = 0; i < 12; i++) for (let j = i + 1; j < 12; j++) {
    if (share(i, j)) continue
    const [a, b] = flat[i], [c, d] = flat[j]
    if (side(a, b, c) * side(a, b, d) < 0 && side(c, d, a) * side(c, d, b) < 0) out.push(`${i}x${j}`)
  }
  return out.join(' ')
}
const signature = (eye) => {
  const faces = [0, 1, 2].map((c) => (eye[c] > half[c] ? 1 : eye[c] < -half[c] ? -1 : 0)).join()
  const diagonals = [[0, 1], [1, 2], [0, 2]].map(([a, b]) => (Math.abs(eye[a]) / half[a] > Math.abs(eye[b]) / half[b] ? '>' : '<')).join('')
  return `${faces}|${diagonals}`
}
const seen = new Map(), counts = {}
let conflicts = 0, random = 1
const next = () => ((random = (random * 48271) % 2147483647) / 2147483647)
const N = 200000
for (let i = 0; i < N; i++) {
  const z = 2 * next() - 1, t = 2 * Math.PI * next(), r = Math.sqrt(1 - z * z), eye = [7.5 * r * Math.cos(t), 7.5 * r * Math.sin(t), 7.5 * z]
  const key = signature(eye), value = crossings(eye)
  if (seen.has(key) && seen.get(key) !== value) conflicts++
  seen.set(key, value)
  const x = value ? value.split(' ').length : 0
  counts[x] = (counts[x] ?? 0) + 1
}
console.log({ samples: N, chambers: seen.size, conflicts, crossingsPerView: counts })
