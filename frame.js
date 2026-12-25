import { clamp, mix, smoothstep, segmentDistance, cross2 } from './vector.js'

export const AXES = [0, 1, 2]
export const FAR = 1e3
const NEAR = 24
export const dot = (p, q) => p[0] * q[0] + p[1] * q[1]
export const minus = (p, q) => [p[0] - q[0], p[1] - q[1]]
export const others = (i) => [(i + 1) % 3, (i + 2) % 3]
export const spot = (i, t, j, tj, k, tk) => { const c = [0, 0, 0]; c[i] = t; c[j] = tj; c[k] = tk; return c }

const convexHull = (points) => {
  const sorted = [...points].sort((p, q) => p[0] - q[0] || p[1] - q[1])
  const chain = (list) => list.reduce((out, p) => {
    while (out.length > 1 && cross2(minus(out.at(-1), out.at(-2)), minus(p, out.at(-1))) <= 1e-9) out.pop()
    return [...out, p]
  }, []).slice(0, -1)
  return [...chain(sorted), ...chain(sorted.reverse())]
}

const planesOf = (ring) => {
  const middle = [ring.reduce((t, p) => t + p[0], 0) / ring.length, ring.reduce((t, p) => t + p[1], 0) / ring.length]
  return ring.flatMap((p, n) => {
    const d = minus(ring[(n + 1) % ring.length], p)
    const l = Math.hypot(...d)
    if (l < 1e-3) return []
    const normal = [-d[1] / l, d[0] / l]
    const level = dot(normal, p)
    return dot(normal, middle) > level ? [-normal[0], -normal[1], -level] : [...normal, level]
  })
}

const beyond = (planes, x, y) => {
  let value = -FAR
  for (let n = 0; n < planes.length; n += 3) {
    const v = x * planes[n] + y * planes[n + 1] - planes[n + 2]
    if (v > value) value = v
  }
  return value
}

export const along = (edge, x) => [edge.tail[0] + edge.direction[0] * x, edge.tail[1] + edge.direction[1] * x]
export const beside = (edge, side, x, height) => [0, 1].map((n) => edge.tail[n] + edge.direction[n] * x + edge.normal[n] * side * height)
export const distanceTo = (edge, p) => segmentDistance(p[0], p[1], ...edge.hub, ...edge.tail)
export const shareOf = (edge, p) => clamp(dot(minus(p, edge.tail), edge.direction), 0, edge.length)
export const cornerOf = (edge, end) => spot(edge.i, end, edge.j, edge.tj, edge.k, edge.tk).join()

export const frameAt = (m, s) => {
  const eye = AXES.map((i) => m[6 + i])
  const at = (c) => {
    const v = AXES.map((i) => c[i] * s.half[i])
    const zoom = s.camera / (s.camera - eye[0] * v[0] - eye[1] * v[1] - eye[2] * v[2])
    return [(m[0] * v[0] + m[1] * v[1] + m[2] * v[2]) * zoom, (m[3] * v[0] + m[4] * v[1] + m[5] * v[2]) * zoom]
  }
  const sign = eye.map((e) => (e >= 0 ? 1 : -1))
  const lean = AXES.map((i) => clamp((eye[i] * s.camera) / s.half[i], -1, 1))
  const turning = lean.map((v) => Math.abs(v) < 1)

  const faces = AXES.flatMap((i) => [1, -1].map((side) => {
    const [j, k] = others(i)
    const corner = (tj, tk) => at(spot(i, side, j, tj, k, tk))
    const ring = [corner(-1, -1), corner(1, -1), corner(1, 1), corner(-1, 1)]
    const lengths = ring.map((p, n) => Math.hypot(...minus(ring[(n + 1) % 4], p)))
    const area = Math.abs(cross2(minus(ring[2], ring[0]), minus(ring[3], ring[1]))) / 2
    const thickness = (2 * area) / (lengths[0] + lengths[1] + lengths[2] + lengths[3])
    const seen = side * eye[i] * s.camera > s.half[i]
    return { i, j, k, side, ring, corner, thickness, seen, open: smoothstep(s.closed, s.open, thickness), solid: smoothstep(s.closed, s.thin, thickness) }
  }))
  const faceAt = (i, side) => faces[i * 2 + (side > 0 ? 0 : 1)]

  const edges = AXES.flatMap((i) => {
    const [j, k] = others(i)
    return [1, -1].flatMap((tj) => [1, -1].flatMap((tk) => {
      const [fj, fk] = [faceAt(j, tj), faceAt(k, tk)]
      const kind = fj.seen && fk.seen ? 'front' : fj.seen || fk.seen ? 'rim' : 'back'
      const heading = kind === 'back' ? -sign[i] : sign[i]
      const hub = at(spot(i, heading, j, tj, k, tk))
      const tail = at(spot(i, -heading, j, tj, k, tk))
      const length = Math.hypot(...minus(hub, tail))
      if (length < 1) return []
      const direction = [(hub[0] - tail[0]) / length, (hub[1] - tail[1]) / length]
      const slimmest = Math.min(fj.thickness, fk.thickness)
      const shut = kind === 'rim' ? Math.max(...[fj, fk].map(({ seen, open, thickness }) => (seen ? 0 : (1 - open) * Math.min(thickness, s.open)))) : 0
      const middle = spot(i, 0, j, tj, k, tk)
      const size = 1 + s.depth * AXES.reduce((depth, n) => depth + (eye[n] * middle[n] * s.half[n]) / Math.hypot(s.half[j], s.half[k]), 0)
      const width = kind === 'rim' ? 0 : size * mix(s.hairline * smoothstep(0, s.closed, slimmest), s.corridor, smoothstep(s.closed, s.thin, slimmest))
      return [{ name: `${kind} ${'xyz'[i]}${tj > 0 ? '+' : '-'}${tk > 0 ? '+' : '-'}`, i, j, k, tj, tk, fj, fk, kind, heading, hub, tail, length, direction, normal: [-direction[1], direction[0]], shut, firm: smoothstep(s.closed, 15, slimmest), cut: smoothstep(s.closed, s.open, slimmest), beam: s.beam * size, pitch: s.pitch * mix(1, size, s.stretch), width }]
    }))
  })
  const [fronts, backs] = ['front', 'back'].map((kind) => edges.filter((edge) => edge.kind === kind))

  const crossing = (i, side) => {
    const [j, k] = others(i)
    const a = at(spot(i, -1, j, sign[j], k, sign[k]))
    const b = at(spot(i, 1, j, sign[j], k, sign[k]))
    const r = minus(b, a)
    let best = { miss: FAR, point: side > 0 ? b : a }
    for (const [n, o] of [[j, k], [k, j]]) {
      const p = at(spot(i, side, o, -sign[o], n, -1))
      const d = minus(at(spot(i, side, o, -sign[o], n, 1)), p)
      const det = cross2(r, d)
      if (Math.abs(det) < 1e-9) continue
      const w = cross2(minus(p, a), r) / det
      const u = cross2(minus(p, a), d) / det
      const t = clamp(w, 0, 1)
      const miss = Math.abs(w - t) + Math.abs(u - clamp(u, 0, 1))
      if (miss < best.miss) best = { miss, point: [p[0] + d[0] * t, p[1] + d[1] * t] }
    }
    return best
  }
  const knotOf = (front) => {
    if (turning[front.i]) return along(front, mix(...[-1, 1].map((side) => shareOf(front, crossing(front.i, side).point)), (1 - lean[front.i]) / 2))
    const { miss, point } = crossing(front.i, -sign[front.i])
    return miss < 1e-6 ? point : front.hub
  }
  const keptOf = ({ i, j, k, side, seen }) => {
    if (seen) {
      const arms = fronts.filter((edge) => edge.i === j || edge.i === k)
      const arm = arms.find((edge) => turning[edge.i]) ?? arms.find((edge) => crossing(edge.i, -sign[edge.i]).miss < 1e-6) ?? arms[0]
      return arm ? knotOf(arm) : at(spot(i, side, j, lean[j], k, lean[k]))
    }
    if (turning[j]) return at(spot(i, side, j, lean[j], k, -sign[k]))
    if (turning[k]) return at(spot(i, side, k, lean[k], j, -sign[j]))
    return crossing(i, side).point
  }
  const windows = faces.filter(({ open }) => open < 1).map((face) => {
    const { j, k, ring, corner, seen, open } = face
    const spread = [ring[1], ring[2]].map((p, n) => minus(p, ring[(n + 3) % 4]))
    const d = Math.hypot(...spread[0]) > Math.hypot(...spread[1]) ? spread[0] : spread[1]
    const n = Math.hypot(...d)
    const direction = [d[0] / n, d[1] / n]
    const levels = ring.map((p) => dot(p, direction))
    const [least, most] = [Math.min(...levels), Math.max(...levels)]
    const kept = clamp(dot(keptOf(face), direction), least, most)
    const way = seen ? 1 : -1
    const near = corner(way * sign[j], way * sign[k])
    const inner = [corner(-way * sign[j], way * sign[k]), corner(way * sign[j], -way * sign[k])].map((end, n, ends) => {
      const e = minus(end, near)
      const l = Math.hypot(...e)
      const flip = cross2(e, minus(ends[1 - n], near)) > 0 ? 1 : -1
      return { normal: [(-e[1] / l) * flip, (e[0] / l) * flip], spare: 60 * smoothstep(20, 8, l) }
    })
    return { planes: planesOf(ring), direction, near, inner, slope: 3 * (1 - open ** 2), low: kept - open * (kept - least + s.spare), high: kept + open * (most - kept + s.spare) }
  })
  const hull = planesOf(convexHull([...faceAt(0, 1).ring, ...faceAt(0, -1).ring]))
  const outside = (x, y) => {
    let value = beyond(hull, x, y)
    if (value > NEAR) return value
    for (let n = 0; n < windows.length; n++) {
      const { planes, direction, near, inner, slope, low, high } = windows[n]
      const depth = -beyond(planes, x, y)
      if (depth <= value) continue
      const u = x * direction[0] + y * direction[1]
      const [p, q] = inner
      const [a, b] = [x - near[0], y - near[1]]
      const height = Math.min(a * p.normal[0] + b * p.normal[1] + p.spare, a * q.normal[0] + b * q.normal[1] + q.spare)
      value = Math.max(value, Math.min(depth, 0.32 * (Math.max(low - u, u - high) + slope * height)))
    }
    return value
  }
  return { at, faces, faceAt, edges, fronts, backs, outside }
}
