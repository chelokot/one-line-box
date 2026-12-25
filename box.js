import { clamp, mix, mixPoint, smoothstep, segmentDistance, cross2 } from './vector.js'

export const style = {
  pitch: 10.5,
  half: [199.5, 126, 157.5],
  camera: 2000,
  corridor: 6.5,
  hairline: 1.8,
  beam: 11.8,
  depth: 0.32,
  stretch: 0.3,
  closed: 2.5,
  open: 6,
  thin: 38,
  slit: 11.5,
  hub: 12,
  gap: 5.5,
  tuck: 1.5,
  skewSoftness: 0.2,
  wobble: 5,
  fan: 5,
  wander: 0.25,
  splay: 1.3,
  blunt: 3.5,
  hook: 0.15,
  lean: 1,
  spread: 0.7,
  upright: 0.1,
  spare: 25,
  steepness: 5,
}

const AXES = [0, 1, 2]
const FAR = 1e3
const NEAR = 24
const LEAD = 3
const RANK = { back: 0, rim: 1, front: 2 }
const dot = (p, q) => p[0] * q[0] + p[1] * q[1]
const minus = (p, q) => [p[0] - q[0], p[1] - q[1]]
const others = (i) => [(i + 1) % 3, (i + 2) % 3]
const spot = (i, t, j, tj, k, tk) => { const c = [0, 0, 0]; c[i] = t; c[j] = tj; c[k] = tk; return c }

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

export const sceneAt = (m, s = style) => {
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

  const edges = []
  for (const i of AXES) {
    const [j, k] = others(i)
    for (const tj of [1, -1]) for (const tk of [1, -1]) {
      const [fj, fk] = [faceAt(j, tj), faceAt(k, tk)]
      const kind = fj.seen && fk.seen ? 'front' : fj.seen || fk.seen ? 'rim' : 'back'
      const heading = kind === 'back' ? -sign[i] : sign[i]
      const hub = at(spot(i, heading, j, tj, k, tk))
      const tail = at(spot(i, -heading, j, tj, k, tk))
      const length = Math.hypot(...minus(hub, tail))
      if (length < 1) continue
      const direction = [(hub[0] - tail[0]) / length, (hub[1] - tail[1]) / length]
      const solid = Math.min(fj.solid, fk.solid)
      const firm = smoothstep(s.closed, 15, Math.min(fj.thickness, fk.thickness))
      const middle = spot(i, 0, j, tj, k, tk)
      const size = 1 + s.depth * AXES.reduce((depth, n) => depth + (eye[n] * middle[n] * s.half[n]) / Math.hypot(s.half[j], s.half[k]), 0)
      const beam = s.beam * size
      const pitch = s.pitch * mix(1, size, s.stretch)
      const width = kind === 'rim' ? 0 : size * mix(s.hairline, s.corridor, smoothstep(s.closed, s.thin, Math.min(fj.thickness, fk.thickness)))
      edges.push({ name: `${kind} ${'xyz'[i]}${tj > 0 ? '+' : '-'}${tk > 0 ? '+' : '-'}`, i, j, k, tj, tk, fj, fk, kind, heading, hub, tail, length, direction, normal: [-direction[1], direction[0]], solid, firm, beam, pitch, width, base: kind === 'rim' ? 0 : width })
    }
  }
  const fronts = edges.filter(({ kind }) => kind === 'front')
  const backs = edges.filter(({ kind }) => kind === 'back')
  const distanceTo = (edge, p) => segmentDistance(p[0], p[1], edge.hub[0], edge.hub[1], edge.tail[0], edge.tail[1])
  const along = (edge, x) => [edge.tail[0] + edge.direction[0] * x, edge.tail[1] + edge.direction[1] * x]
  const shareOf = (edge, p) => clamp(dot(minus(p, edge.tail), edge.direction), 0, edge.length)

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

  for (const edge of fronts) {
    if (turning[edge.i]) {
      const [low, high] = [-1, 1].map((side) => shareOf(edge, crossing(edge.i, side).point))
      edge.cut = mix(low, high, (1 - lean[edge.i]) / 2)
      edge.pieces = [[0, edge.cut - s.slit], [edge.cut + s.slit, edge.length]]
      continue
    }
    const { miss, point } = crossing(edge.i, -sign[edge.i])
    edge.raw = miss < 1e-6 ? edge.length - shareOf(edge, point) : null
  }
  const hubs = fronts.filter(({ i }) => !turning[i])
  for (const edge of hubs) {
    if (edge.raw === null) continue
    const partner = hubs.find((other) => other !== edge && other.raw !== null)
    const near = partner ? smoothstep(14, 80, partner.raw) : 1
    edge.back = edge.raw * mix(1, near, smoothstep(s.closed, 8, faceAt(edge.i, sign[edge.i]).thickness))
  }
  const deepest = Math.max(0, ...hubs.map(({ back }) => (back ?? 0) - s.slit))
  const joined = clamp(deepest / s.hub, 0, 1)
  for (const edge of hubs) {
    if (edge.raw === null) {
      edge.cut = edge.length
      edge.pieces = [[0, edge.length - s.hub * (1 - joined)]]
      continue
    }
    const inner = Math.max(0, edge.back - s.slit)
    edge.cut = edge.length - edge.back
    edge.pieces = [[0, edge.length - Math.max(mix(s.hub, 2 * s.slit, joined), edge.back + s.slit)], [edge.length - inner * smoothstep(0, 40, inner), edge.length]]
  }

  const keptOf = ({ i, j, k, side, seen }) => {
    if (seen) {
      const arms = fronts.filter((edge) => (edge.i === j || edge.i === k) && edge.pieces)
      const arm = arms.find((edge) => turning[edge.i]) ?? arms.find(({ raw }) => raw !== null) ?? arms[0]
      return arm ? along(arm, arm.cut) : at(spot(i, side, j, lean[j], k, lean[k]))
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

  const shade = (p, edge, among = fronts) => {
    let c = FAR
    for (const front of among) c = Math.min(c, distanceTo(front, p) - (front.width + edge.width + 2 * front.beam + (front.i === edge.i ? s.gap : s.tuck)))
    return c
  }
  const cornerOf = (edge, end) => spot(edge.i, end, edge.j, edge.tj, edge.k, edge.tk).join()
  const surplus = new Map()
  for (const edge of backs) {
    const steps = Math.ceil(edge.length / 3)
    const samples = Array.from({ length: steps + 1 }, (_, n) => shade(along(edge, (edge.length * n) / steps), edge))
    const u = (n) => (edge.length * n) / steps
    const advance = (list, steepness = s.steepness) => list.reduce((reach, c, n) => {
      const before = n ? list[n - 1] : c
      const stop = before > 0 && c < 0 ? mix(u(n - 1), u(n), before / (before - c)) : FAR
      return Math.min(reach, stop, u(n) + steepness * Math.max(0, c))
    }, edge.length)
    edge.outer = advance(samples)
    edge.inner = advance([...samples].reverse())
    const beside = fronts.filter(({ i }) => i === edge.i)
    const parallel = samples.map((_, n) => shade(along(edge, u(n)), edge, beside))
    edge.clear = [parallel, [...parallel].reverse()].map((list) => advance(list, 4 * s.steepness))
    edge.middle = s.steepness * Math.max(0, samples[Math.floor(steps / 2)])
    if (turning[edge.i]) continue
    const key = cornerOf(edge, edge.heading)
    surplus.set(key, Math.max(surplus.get(key) ?? 0, 3 * (Math.min(...samples.map((c, n) => u(n) + s.steepness * c)) - edge.length)))
  }
  const attached = (edge, end) => Math.max(0, surplus.get(cornerOf(edge, end)) ?? 0, FAR * smoothstep(-2.5, -0.2, outside(...(end === edge.heading ? edge.hub : edge.tail))))
  for (const edge of backs) {
    const { i, length, heading } = edge
    const clear = s.hairline + s.corridor + 2 * s.beam + s.gap
    if (turning[i]) {
      const amount = Math.abs(lean[i])
      const half = length / 2 - s.slit
      const limit = (reach, end) => Math.max(0, Math.min(reach, mix(edge.middle, FAR, amount), attached(edge, end)))
      edge.pieces = [[0, limit(mix(half, 0, amount), -heading)], [length - limit(Math.min(mix(half, length - clear, amount), mix(FAR, edge.inner, amount)), heading), length]]
      continue
    }
    const shown = smoothstep(0, 40, faceAt(i, sign[i]).thickness)
    edge.pieces = [[0, edge.outer * shown], [length - Math.min(edge.inner, attached(edge, heading), length - clear * (1 - shown)), length]]
  }

  for (const front of fronts) {
    if (!(front.cut > 0 && front.cut < front.length)) continue
    const crossings = backs.filter(({ i }) => i !== front.i).map((back) => {
      const det = cross2(front.direction, back.direction)
      if (Math.abs(det) < 1e-3) return { weight: 0 }
      const x = cross2(minus(back.tail, front.tail), back.direction) / det
      const y = cross2(minus(back.tail, front.tail), front.direction) / det
      const inside = smoothstep(0, 30, Math.min(y, back.length - y)) * smoothstep(30, 60, Math.min(x, front.length - x))
      return { back, x, y, weight: inside * smoothstep(1.4 * front.pitch, 0.4 * front.pitch, Math.abs(x - front.cut)) * Math.min(front.firm, back.firm) }
    })
    const best = crossings.reduce((p, q) => (q.weight > p.weight ? q : p), { weight: 0 })
    front.met = best
    const tighter = (1 - best.weight) * Math.max(0, s.slit - front.width - front.pitch / 4)
    front.pieces[0][1] += tighter
    front.pieces[1][0] -= tighter
    if (best.weight === 0) continue
    const { back, y } = best
    const [low, high] = back.pieces
    const walls = fronts.filter(({ i }) => i !== back.i).flatMap((wall) => {
      const det = cross2(wall.direction, back.direction)
      if (Math.abs(det) < 1e-3) return []
      const x = cross2(minus(back.tail, wall.tail), back.direction) / det
      if (x < -20 || x > wall.length + 20) return []
      return [{ at: cross2(minus(back.tail, wall.tail), wall.direction) / det, reach: (wall.width + 2 * wall.beam + back.width) / Math.max(0.35, Math.abs(det)) }]
    })
    if (low[1] < y) low[1] = mix(low[1], Math.max(low[1], Math.min(...walls.filter(({ at }) => at > low[1]).map(({ at, reach }) => at - reach), back.clear[0])), best.weight)
    if (high[0] > y) high[0] = mix(high[0], Math.min(high[0], Math.max(...walls.filter(({ at }) => at < high[0]).map(({ at, reach }) => at + reach), back.length - back.clear[1])), best.weight)
  }

  const capsules = []
  const narrowest = (edge, end) => Math.min(...edges.filter((other) => other.pieces && [1, -1].some((far) => cornerOf(other, far) === cornerOf(edge, end))).map(({ width }) => width))
  for (const edge of edges) if (edge.pieces) {
    const [head, foot] = [-edge.heading, edge.heading].map((end) => edge.width - narrowest(edge, end))
    for (const [from, to] of edge.pieces) {
      const [start, end] = [Math.max(from, head), Math.min(to, edge.length - foot)]
      const radius = edge.width * clamp((end - start) / 8, 0, 1)
      if (end > start) capsules.push([...along(edge, start), ...along(edge, end), radius, radius, `${edge.name} corridor`])
      if (edge.kind !== 'front') continue
      const corner = edge.pitch / 4
      for (const [tip, way] of [[end, 1], [start, -1]]) {
        const shoulder = Math.max(0, radius - corner) * smoothstep(0, 12, Math.min(tip, edge.length - tip))
        const [x, y] = along(edge, tip + way * shoulder)
        const [a, b] = edge.normal.map((v) => v * shoulder)
        capsules.push([x - a, y - b, x + a, y + b, corner, corner, `${edge.name} shoulder`])
      }
    }
    edge.lanes = edge.pieces.filter(([from, to]) => to > from).map(([from, to]) => ({ ends: [...along(edge, from), ...along(edge, to)], length: to - from, width: edge.width }))
    const filled = edge.width * smoothstep(s.closed, 0.4 * s.closed, Math.min(edge.fj.thickness, edge.fk.thickness))
    if (filled > 0) capsules.push([...edge.tail, ...edge.hub, filled, filled, `${edge.name} outline`])
  }

  const same = (p, q) => Math.abs(p[0] - q[0]) + Math.abs(p[1] - q[1]) < 1e-6
  const skewOf = (edge, n, side) => {
    const c = spot(edge.i, 0, edge.j, edge.tj, edge.k, edge.tk)
    const p = at(c)
    c[n] *= 0.9
    const d = minus(p, at(c)).map((v) => (v * 10) / s.half[n])
    const a = dot(d, edge.direction)
    const b = dot(d, edge.normal)
    return (side * a * b) / (b * b + (s.skewSoftness / 2) * (a * a + b * b) + 0.015)
  }
  for (const edge of edges) {
    const { i, j, k, tj, tk, fj, fk, kind, normal } = edge
    const inward = (n, o, t) => { const c = spot(i, 0, n, n === j ? tj : tk, o, t); const p = at(c); c[o] = t * 0.9; return Math.sign(dot(minus(at(c), p), normal)) || 1 }
    edge.skews = {}
    if (kind === 'rim') {
      const [shown, hidden] = fj.seen ? [j, k] : [k, j]
      const side = shown === j ? inward(j, k, tk) : inward(k, j, tj)
      edge.sides = [{ side, beds: fj.seen ? [fj, fk] : [fk, fj] }]
      for (const turn of [1, -1]) edge.skews[turn] = [skewOf(edge, hidden, -turn), skewOf(edge, shown, turn)]
      continue
    }
    edge.sides = [{ side: inward(j, k, tk), into: j, plane: k, beds: [fj] }, { side: inward(k, j, tj), into: k, plane: j, beds: [fk] }]
    for (const { side, into, plane } of edge.sides) edge.skews[side] = [skewOf(edge, into, -side), skewOf(edge, plane, side)]
    for (const side of [1, -1]) edge.skews[side] ??= [...edge.skews[-side]].reverse()
  }

  const wheelOf = (face, edge) => {
    const along = edge.i === face.j
    const t = along ? (edge.j === face.k ? edge.tj : edge.tk) : (edge.j === face.j ? edge.tj : edge.tk)
    return along ? -t : t
  }
  for (const edge of edges) for (const side of [1, -1]) {
    const [inner, outer] = edge.skews[side]
    const [hook, tilt] = [(inner + outer) / 2, (outer - inner) / 2]
    const bent = s.hook * Math.tanh(4 * hook) + (1 - s.hook) * hook
    edge.skews[side] = [bent - tilt * (1 - s.upright), bent + tilt * (1 - s.upright)]
  }
  const shared = (edge, other) => [edge.fj, edge.fk].find((face) => face === other.fj || face === other.fk)
  const cornersOf = (edge) => [-1, 1].map((t) => cornerOf(edge, t))
  const meeting = (edge, other) => [-1, 1].find((t) => cornersOf(other).includes(cornerOf(edge, t)))
  for (const edge of edges) edge.ties = new Map(edges.filter((other) => other !== edge).map((other) => [other, { face: shared(edge, other), end: meeting(edge, other) }]))
  const beats = (edge, other) => RANK[edge.kind] > RANK[other.kind]
  const cornerAt = (edge, end, { beds, side }) => {
    const face = beds.find((bed) => [...edge.ties].some(([other, tie]) => tie.end === end && tie.face === bed && other.kind !== 'rim')) ?? beds[0]
    const inward = end === edge.heading ? -1 : 1
    const [inner, outer] = edge.skews[side].map((skew) => skew * inward)
    const n = face.i === edge.j ? edge.k : edge.j
    const c = spot(edge.i, end, edge.j, edge.tj, edge.k, edge.tk)
    const p = at(c)
    c[n] = -c[n]
    const q = at(c)
    const d = minus(q, p)
    const l = Math.hypot(...d)
    const other = edges.find((e) => e.i === n && ((same(e.hub, p) && same(e.tail, q)) || (same(e.tail, p) && same(e.hub, q))))
    const [a, b] = l < 1 ? [0, 1] : [(inward * dot(d, edge.direction)) / l, Math.abs(dot(d, edge.normal)) / l]
    const slope = (a * b) / (b * b + 0.02)
    const arm = clamp(slope, -s.splay, s.splay)
    const margin = ((other?.base ?? 0) + s.gap) / Math.max(b, 0.25)
    const reach = Math.max(...[[0, inner], [1, 0], [2, arm]].map(([beams, shift]) => Math.min(edge.base + beams * edge.beam, 0.5 * l * b) * slope - shift * edge.beam))
    const calm = smoothstep(15, 60, face.thickness)
    if (other?.kind === edge.kind) {
      const half = clamp((1 + a) / Math.max(b, 0.1), 0, 2)
      return { meets: true, calm, bend: [-inward * half, inward * half], step: Math.max(0.5 * edge.pitch, (edge.base + edge.beam) * half) }
    }
    return { wins: !other || beats(edge, other), calm, inward, slope, bend: [null, inward * arm], step: mix(0.5 * edge.pitch, clamp(margin + reach, 0.5 * edge.pitch, s.blunt * edge.pitch), calm) }
  }
  for (const edge of edges) for (const flank of edge.sides) flank.ends = [-edge.heading, edge.heading].map((end) => cornerAt(edge, end, flank))
  const past = (edge, p) => {
    const q = minus(p, edge.tail)
    const across = dot(q, edge.normal)
    const [inner, outer] = edge.skews[across < 0 ? -1 : 1]
    const w = clamp(Math.abs(across), edge.base, edge.base + 2 * edge.beam) - edge.base - edge.beam
    const slant = w < 0 ? inner * Math.min(1, Math.abs(across) / edge.beam) : outer
    const shifted = dot(q, edge.direction) - Math.abs(w) * slant
    return Math.max(-shifted, shifted - edge.length) / Math.hypot(1, slant * Math.min(1, Math.abs(w) / edge.beam))
  }
  const behind = (edge, other, p, side) => {
    const near = along(other, shareOf(other, p))
    return Math.max(0, -side * dot(minus(near, edge.tail), edge.normal))
  }
  const clearance = (edge, beds, p, height, side) => {
    if (height < edge.base) return FAR
    let c = 2.5 * (2 - outside(...p) - Math.min(0.9 * height, s.gap - 1))
    const own = Math.max(0, height - edge.base)
    const hidden = edge.kind === 'back'
    for (const other of edges) {
      if (other === edge) continue
      const free = distanceTo(other, p) - other.base - s.gap
      const { face, end } = edge.ties.get(other)
      const both = Math.min(edge.firm, other.firm)
      const short = Math.min(s.wobble - own, free)
      let value = 6 * (free + (end === undefined ? 3.5 : s.gap + 3))
      if (beds.includes(face) && end !== undefined) {
        value = beats(edge, other)
          ? 6 * (free + 1.5)
          : Math.max(6 * (free + 1.5 - 2 * other.beam), edge.kind === other.kind ? 3 * (free + s.gap + 2 - own) : short)
      } else if (beds.includes(face)) {
        const share = mix(0.5, 0.5 + 0.3 * wheelOf(face, edge), smoothstep(4.4 * s.beam, 2.4 * s.beam, face.thickness))
        value = 2 * (free * share - (own + 2) * (1 - share))
      } else if (hidden && other.kind !== 'back' && end === undefined) {
        value = Math.max(6 * (free + 1 - Math.max(0, 2 * other.beam - Math.max(0, past(other, p)))), mix(short, free - 2 * other.beam, both))
      } else if (!hidden && other.kind === 'back' && end === undefined) {
        let apart = FAR
        for (const { ends, length, width } of other.lanes) apart = Math.min(apart, segmentDistance(...p, ...ends) - width - s.gap - 1 + 8 * Math.max(0, 8 - length))
        value = mix(free, apart, both)
      }
      if (value < c) c = Math.min(c, value + 10 * behind(edge, other, p, side))
    }
    return c
  }

  for (const front of fronts) {
    const best = front.met
    if (!best) continue
    for (const flank of front.sides) {
      const [inner, outer] = front.skews[flank.side]
      flank.slot = { x: front.cut - inner * front.beam, inner, outer, weight: 0 }
      if (best.weight === 0) continue
      const { back, y } = best
      const bend = (inner + outer) / 2
      const across = dot(back.direction, front.normal) * flank.side
      const slope = clamp((dot(back.direction, front.direction) / across) * (1 + front.base / (2 * front.beam)), -1.4, 1.4)
      const open = across > 0 ? back.pieces[1][0] : back.pieces[0][1]
      const away = ((open - y) * across) / (front.width + 2 * front.beam + s.gap + back.width)
      const weight = best.weight * smoothstep(0, 0.5, away) * smoothstep(2.2, 1.3, away)
      if (weight === 0) continue
      const [low, high] = [mix(inner, bend - slope, weight), mix(outer, bend + slope, weight)]
      const x = front.cut - low * front.beam
      flank.slot = { x, inner: low, outer: high, weight }
      const spotAt = (t, height) => [front.tail[0] + front.direction[0] * t + front.normal[0] * flank.side * height, front.tail[1] + front.direction[1] * t + front.normal[1] * flank.side * height]
      const way = [along(back, open), spotAt(x + front.beam * high, front.base + 2 * front.beam), spotAt(x, front.base + front.beam), spotAt(x + front.beam * low, front.base + back.pitch / 4)]
      const spans = way.slice(1).map((p, n) => Math.hypot(...minus(p, way[n])))
      let left = weight * (spans[0] + spans[1] + spans[2])
      const radius = (front.pitch / 4) * clamp(left / 8, 0, 1)
      for (let n = 0; n < 3 && left > 0; n++) {
        const t = Math.min(1, left / (spans[n] || 1))
        const ends = [...way[n], ...mixPoint(way[n], way[n + 1], t)]
        const thin = n ? (radius * front.beam) / Math.max(front.beam, spans[n]) : radius
        capsules.push([...ends, thin, thin, `${back.name} tuck`])
        left -= spans[n]
      }
    }
  }

  const bendAt = (edge, x, { side, ends, slot }) => {
    const near = slot ? 1 - smoothstep(0.8 * edge.pitch, 5 * edge.pitch, Math.abs(x - slot.x)) : 0
    const turned = ends.map(({ wins, meets, calm, step }, n) => (wins || meets ? calm * (1 - smoothstep(0, s.fan * edge.pitch, (n ? edge.length - x : x) - step)) : 0))
    return [slot?.inner ?? 0, slot?.outer ?? 0].map((tucked, half) => ends.reduce((skew, { bend }, n) => mix(skew, bend[half] ?? skew, turned[n]), mix(edge.skews[side][half] + s.wander * drift(edge, x, side * (1 + half)), tucked, near)))
  }
  const drift = (edge, x, voice) => {
    const phase = edge.i * 2.1 + edge.tj * 1.3 + edge.tk * 0.7 + voice * 2.9
    return (Math.sin(x / 13 + phase) + Math.sin(x / 31 + 1.7 * phase) + Math.sin(x / 7.3 - phase)) / 3
  }
  const plug = (edge, x, flank, { inward, slope, calm }, end) => {
    const [inner, outer] = bendAt(edge, x, flank)
    const across = (h) => edge.base + h * edge.beam
    const shift = (h) => edge.beam * (h < 1 ? inner * (1 - h) : outer * (h - 1))
    const inside = (h) => inward * (x - end + shift(h)) - across(h) * slope
    let top = 0
    while (top < 2 && inside(top) > 0) top += 0.05
    const at = (h) => [0, 1].map((n) => edge.tail[n] + edge.direction[n] * (x + shift(h)) + edge.normal[n] * flank.side * across(h))
    const root = [0, 1].map((n) => edge.tail[n] + edge.direction[n] * (x + shift(0)))
    const radius = edge.pitch / 4 * 1.3 * calm
    const line = [root, at(0), at(Math.min(top, 1)), at(top)]
    for (let n = 1; n < line.length; n++) capsules.push([...line[n - 1], ...line[n], radius, radius, `${edge.name} plug`])
  }
  const barb = (edge, x, flank, weight) => {
    const { side, beds } = flank
    const rim = edge.kind === 'rim'
    const { base, length } = edge
    const beam = edge.beam * (1 + 0.5 * s.wander * drift(edge, x, 3 * side))
    const [inner, outer] = bendAt(edge, x, flank)
    const lower = beam * inner
    const point = (across, shift) => [
      edge.tail[0] + edge.direction[0] * (x + shift) + edge.normal[0] * side * across,
      edge.tail[1] + edge.direction[1] * (x + shift) + edge.normal[1] * side * across,
    ]
    const lead = rim ? LEAD : 0
    const knots = [[-lead, lower], [base, lower], [base + beam, 0], [base + 2 * beam, beam * outer]]
    const root = point(0, lower)
    let rooted = smoothstep(rim ? -LEAD : -1, rim ? -0.5 : -0.2, outside(...root))
    for (const [from, to] of edge.pieces ?? []) {
      const inside = Math.min(from === 0 ? FAR : x + lower - from, to === length ? FAR : to - x - lower) + (edge.kind === 'front' ? edge.width : 0)
      rooted = Math.max(rooted, to - from > 2 ? smoothstep(-0.6 * edge.width, edge.pitch * 0.2, inside) * clamp((to - from) / 8, 0, 1) : 0)
    }
    const share = weight * rooted
    if (share <= 0) return
    let u = -lead
    let reach = FAR
    let last = null
    for (let n = 0; n < 3; n++) {
      const [a0, b0] = knots[n]
      const [a1, b1] = knots[n + 1]
      const l = Math.hypot(a1 - a0, b1 - b0)
      for (let q = n ? 1 : 0; q <= 3; q++) {
        const across = mix(a0, a1, q / 3)
        const free = clearance(edge, beds, point(across, mix(b0, b1, q / 3)), across, side)
        const here = u + (l * q) / 3
        if (last && last.free > 0 && free < 0) reach = Math.min(reach, mix(last.here, here, last.free / (last.free - free)))
        reach = Math.min(reach, here + s.steepness * Math.max(0, free))
        last = { free, here }
      }
      u += l
    }
    let left = (Math.min(u, reach) - edge.pitch / 4) * share + lead
    if (left <= lead) return
    const thickness = edge.pitch / 4 * weight * clamp((left - lead) / 6, 0, 1)
    for (let n = 0; n < 3 && left > 0; n++) {
      const [a0, b0] = knots[n]
      const [a1, b1] = knots[n + 1]
      const l = Math.hypot(a1 - a0, b1 - b0)
      if (l === 0) continue
      const t = Math.min(1, left / l)
      const radius = (thickness * Math.abs(a1 - a0)) / l
      capsules.push([...point(a0, b0), ...point(mix(a0, a1, t), mix(b0, b1, t)), radius, radius, `${edge.name} barb`])
      left -= l
    }
  }

  const fill = (edge, flank, from, to, hidden) => {
    if (to <= from) return
    const slices = 60
    const at = (n) => mix(from, to, n / slices)
    const passed = [0]
    const slice = (to - from) / slices
    const bends = Array.from({ length: slices + 1 }, (_, n) => bendAt(edge, at(n), flank))
    for (let n = 0; n < slices; n++) {
      const density = [0, 1].map((half) => {
        const [before, after] = [bends[n][half], bends[n + 1][half]]
        return clamp(1 + (s.spread * edge.beam * (after - before)) / slice, 0.4, 2) / Math.hypot(1, (s.lean * (before + after)) / 2)
      })
      passed.push(passed[n] + (slice * (density[0] + density[1])) / (2 * edge.pitch))
    }
    const whole = passed[slices]
    const count = Math.floor(whole)
    const born = smoothstep(0.15, 0.85, whole - count)
    if (count + born === 0) return
    const placeOf = (strokes) => {
      const sought = clamp((strokes * whole) / (count + born), 0, whole)
      const n = Math.min(slices, passed.findIndex((p) => p >= sought - 1e-9))
      return n > 0 ? at(n - 1 + (sought - passed[n - 1]) / (passed[n] - passed[n - 1])) : from
    }
    for (let n = 1; n <= count + 1; n++) {
      const x = placeOf(hidden < 0 ? count + born - n : n)
      const last = hidden ? count + 1 : count
      if (n <= last && x > 0 && x < edge.length) barb(edge, x, flank, (n === last ? born : 1) * smoothstep(0, 4, Math.min(x, edge.length - x)))
    }
  }
  for (const edge of edges) for (const flank of edge.sides) {
    const steps = flank.ends.map(({ wins, meets, step }) => (wins || meets ? step : 0))
    const squeeze = Math.min(1, edge.length / (steps[0] + steps[1] || 1))
    const [first, last] = [steps[0] * squeeze, edge.length - steps[1] * squeeze]
    const apart = flank.slot ? edge.pitch * mix(0.5, Math.hypot(1, 0.8 * flank.slot.inner, 0.3), flank.slot.weight) : 0
    const stops = edge.kind === 'back' ? [edge.pieces[0][1] - edge.pitch / 4, edge.pieces[1][0] + edge.pitch / 4] : flank.slot ? [flank.slot.x - apart, flank.slot.x + apart] : []
    if (stops.length > 1 && stops[1] <= stops[0]) stops.pop()
    const anchors = stops.map((x) => clamp(x, first, last))
    for (const x of anchors) barb(edge, x, flank, 1)
    const [near, far] = flank.ends
    if (near.wins || near.meets) barb(edge, first, flank, 1)
    if (far.wins || far.meets) barb(edge, last, flank, 1)
    if (near.wins) for (let x = first - edge.pitch; x > 0; x -= edge.pitch / 2) plug(edge, x, flank, near, 0)
    if (far.wins) for (let x = last + edge.pitch; x < edge.length; x += edge.pitch / 2) plug(edge, x, flank, far, edge.length)
    if (!anchors.length) {
      fill(edge, flank, first, last, first > 0 ? 1 : last < edge.length ? -1 : 0)
      continue
    }
    fill(edge, flank, first, anchors[0], first > 0 ? 0 : -1)
    fill(edge, flank, anchors.at(-1), last, last < edge.length ? 0 : 1)
  }
  return { outside, capsules, edges, lean, open: faces.map(({ open }) => open), thickness: faces.map(({ thickness, seen }) => (seen ? thickness : -thickness)) }
}
