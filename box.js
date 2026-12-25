import { clamp, mix, mixPoint, smoothstep, segmentDistance, cross2 } from './vector.js'

export const style = {
  pitch: 11,
  half: [199.5, 126, 157.5],
  camera: 2000,
  corridor: 6.5,
  hairline: 1.8,
  beam: 12.5,
  frontGain: 0.8,
  backLoss: 1.6,
  closed: 2.5,
  open: 6,
  thin: 38,
  swing: 20,
  slit: 9.25,
  hub: 12,
  gap: 5.5,
  skewSoftness: 0.45,
  wobble: 5,
  spare: 25,
  steepness: 5,
  rank: [1, 2, 0],
}

const AXES = [0, 1, 2]
const FAR = 1e3
const NEAR = 24
const LEAD = 3
const SPREAD = 5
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

const handover = (left, right, at, pitch) => {
  const entered = left.filter((x) => x < at)
  const next = left[entered.length]
  if (next === undefined) return entered
  const before = entered.length ? entered.at(-1) : next - pitch
  const rest = right.filter((x) => x >= next)
  if (!rest.length) return entered
  return [...entered, mix(rest[0], next, (at - before) / (next - before)), ...rest.slice(1)]
}

const layout = (corners, seams, amount, pitch) => {
  const last = corners.length - 1
  const middle = (corners[0] + corners[last]) / 2
  const reach = Math.ceil((corners[last] - corners[0]) / pitch) + 6
  const grid = (n) => {
    const row = Array.from({ length: reach }, (_, m) => (m + 0.5) * pitch)
    return [...row.map((x) => corners[n] - x).reverse(), ...row.map((x) => corners[n] + x)]
  }
  let row = grid(last)
  for (let n = last; n > 0; n--) row = handover(grid(n - 1), row, mix(middle + (last + 1 - 2 * n) * 1.5 * pitch, seams[n - 1], amount), pitch)
  const strokes = row.map((x) => ({ x, weight: 1 }))
  const born = []
  for (let n = 1; n < row.length; n++) {
    const excess = clamp((row[n] - row[n - 1]) / pitch - 1, 0, 1)
    if (excess < 1e-3) continue
    const weight = smoothstep(0.3, 0.7, excess)
    if (weight > 0) born.push({ x: (row[n] + row[n - 1]) / 2, weight })
    for (let away = 0; away < SPREAD; away++) {
      const shift = (pitch / 2) * (weight - excess) * (1 - away / SPREAD)
      if (n + away < row.length) strokes[n + away].x += shift
      if (n - 1 - away >= 0) strokes[n - 1 - away].x -= shift
    }
  }
  return [...strokes, ...born]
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
    return { i, j, k, side, ring, corner, thickness, seen, open: smoothstep(s.closed, s.open, thickness), solid: smoothstep(s.closed, s.thin, thickness), swing: smoothstep(0, s.swing, thickness) }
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
      const beam = s.beam + (kind === 'front' ? s.frontGain : kind === 'back' ? -s.backLoss : 0) * solid
      const width = kind === 'rim' ? 0 : mix(s.hairline, s.corridor, smoothstep(s.closed, s.thin, Math.min(fj.thickness, fk.thickness)))
      edges.push({ name: `${kind} ${'xyz'[i]}${tj > 0 ? '+' : '-'}${tk > 0 ? '+' : '-'}`, i, j, k, tj, tk, fj, fk, kind, heading, hub, tail, length, direction, normal: [-direction[1], direction[0]], solid, firm, beam, width, base: kind === 'rim' ? 0 : width })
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

  const shade = (p, edge) => {
    let c = FAR
    for (const front of fronts) c = Math.min(c, distanceTo(front, p) - (front.width + edge.width + 2 * front.beam + s.gap))
    return c
  }
  const cornerOf = (edge, end) => spot(edge.i, end, edge.j, edge.tj, edge.k, edge.tk).join()
  const surplus = new Map()
  for (const edge of backs) {
    const steps = Math.ceil(edge.length / 3)
    const samples = Array.from({ length: steps + 1 }, (_, n) => shade(along(edge, (edge.length * n) / steps), edge))
    const u = (n) => (edge.length * n) / steps
    const advance = (list) => list.reduce((reach, c, n) => {
      const before = n ? list[n - 1] : c
      const stop = before > 0 && c < 0 ? mix(u(n - 1), u(n), before / (before - c)) : FAR
      return Math.min(reach, stop, u(n) + s.steepness * Math.max(0, c))
    }, edge.length)
    edge.outer = advance(samples)
    edge.inner = advance([...samples].reverse())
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

  const capsules = []
  const stub = s.pitch / 4
  const tuck = (edge, from, way) => {
    const free = (t) => Math.min(FAR, ...fronts.filter(({ i }) => i !== edge.i).map((front) => distanceTo(front, along(edge, from + way * t)) - front.width - stub - s.gap))
    const start = free(0)
    const depth = edge.width + 2 * s.beam
    let t = 0
    for (let n = 0; n < 12; n++) t += Math.max(0, free(t))
    return Math.min(t, 2 * depth) * smoothstep(1.4 * depth, 1.05 * depth, start)
  }
  const narrowest = (edge, end) => Math.min(...edges.filter((other) => other.pieces && [1, -1].some((far) => cornerOf(other, far) === cornerOf(edge, end))).map(({ width }) => width))
  for (const edge of edges) if (edge.pieces) {
    const [head, foot] = [-edge.heading, edge.heading].map((end) => edge.width - narrowest(edge, end))
    for (const [from, to] of edge.pieces) {
      const [start, end] = [Math.max(from, head), Math.min(to, edge.length - foot)]
      const radius = edge.width * clamp((end - start) / 8, 0, 1)
      if (end > start) capsules.push([...along(edge, start), ...along(edge, end), radius, radius, `${edge.name} corridor`])
    }
    edge.lanes = edge.pieces.filter(([from, to]) => to > from).map(([from, to]) => ({ ends: [...along(edge, from), ...along(edge, to)], length: to - from, width: edge.width }))
    if (edge.kind === 'back') for (const [n, [from, to]] of edge.pieces.entries()) {
      const [open, way] = n ? [from, -1] : [to, 1]
      const room = to - from
      if (room <= 0) continue
      const reach = tuck(edge, open, way) * smoothstep(0, 20, room)
      if (reach < 1) continue
      const ends = [...along(edge, open), ...along(edge, open + way * reach)]
      const radius = Math.min(edge.width, stub) * clamp(reach / 6, 0, 1)
      capsules.push([...ends, radius, radius, `${edge.name} tuck`])
      edge.lanes.push({ ends, length: reach, width: radius })
    }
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
      edge.sides = [{ side, fold: fj.thickness < fk.thickness ? fj : fk, bed: fj.seen ? fj : fk }]
      for (const turn of [1, -1]) edge.skews[turn] = [skewOf(edge, hidden, -turn), skewOf(edge, shown, turn)]
      continue
    }
    edge.sides = [{ side: inward(j, k, tk), into: j, plane: k, fold: fk, bed: fj }, { side: inward(k, j, tj), into: k, plane: j, fold: fj, bed: fk }]
    for (const { side, into, plane } of edge.sides) edge.skews[side] = [skewOf(edge, into, -side), skewOf(edge, plane, side)]
    for (const side of [1, -1]) edge.skews[side] ??= [...edge.skews[-side]].reverse()
  }

  const authority = (edge, other) => (edge.i === other.i ? 0.5 : s.rank[edge.i] > s.rank[other.i] ? 1 : 0)
  const cornerAt = (edge, end, face) => {
    const n = face.i === edge.j ? edge.k : edge.j
    const c = spot(edge.i, end, edge.j, edge.tj, edge.k, edge.tk)
    const p = at(c)
    c[n] = -c[n]
    const q = at(c)
    const d = minus(q, p)
    const l = Math.hypot(...d)
    const inward = end === edge.heading ? -1 : 1
    const other = edges.find((e) => e.i === n && ((same(e.hub, p) && same(e.tail, q)) || (same(e.tail, p) && same(e.hub, q))))
    const [a, b] = l < 1 ? [0, 1] : [(inward * dot(d, edge.direction)) / l, Math.abs(dot(d, edge.normal)) / l]
    const slope = (a * b) / (b * b + 0.02)
    const width = other ? other.base : 0
    const first = other && s.rank[n] > s.rank[edge.i] ? width + Math.min(2 * other.beam, 0.5 * l * b) + s.gap : width + s.gap + 1
    return { slope, step: clamp(Math.min(edge.base + edge.beam, 0.5 * l * b) * slope + first / Math.max(b, 0.25), 0.5 * s.pitch, 150) }
  }
  for (const edge of edges) for (const span of edge.sides) {
    const calm = span.fold.swing * smoothstep(15, 60, span.bed.thickness)
    span.ends = [-edge.heading, edge.heading].map((end) => {
      const { slope, step } = cornerAt(edge, end, span.bed)
      return { slope, step: mix(0.5 * s.pitch, step, calm), calm }
    })
  }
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
  const clearance = (edge, p, root, height, side) => {
    if (height < 0) return FAR
    let c = 2.5 * (2 - outside(...p) - Math.min(0.9 * height, s.gap + 1))
    const own = Math.max(0, height - edge.base)
    for (const other of edges) {
      if (other === edge) continue
      const free = distanceTo(other, p) - other.base - s.gap
      const right = authority(edge, other)
      const equal = right === 1 ? 6 * (free + 1 - clamp(distanceTo(other, root) - other.base - s.gap, 0, s.wobble + 3)) : right === 0.5 ? free - 2 - Math.min(2 * other.beam, own) : Math.max(6 * (free + 1 - Math.max(0, 2 * other.beam - Math.max(0, past(other, p)))), Math.min(s.wobble - own, free))
      const both = Math.min(edge.firm, other.firm)
      let value = equal
      if (edge.kind === 'back' && other.kind === 'front') value = mix(equal, free - 2 * other.beam - s.pitch / 4, both)
      if (edge.kind === 'front' && other.kind === 'back') {
        let apart = FAR
        for (const { ends, length, width } of other.lanes) apart = Math.min(apart, segmentDistance(...p, ...ends) - width - s.gap - 1 + 8 * Math.max(0, 8 - length))
        value = mix(equal, apart, both)
      }
      if (value < c) c = Math.min(c, value + 10 * behind(edge, other, p, side))
    }
    return c
  }

  const barb = (edge, x, { side, ends }, weight) => {
    const rim = edge.kind === 'rim'
    const { base, beam, length } = edge
    const turned = ends.map(({ step, calm }, n) => calm * (1 - smoothstep(0, 3.5 * s.pitch, (n ? length - x : x) - step)))
    const [inner, outer] = edge.skews[side].map((skew, n) => {
      const way = n ? 1 : -1
      return skew * (1 - turned[0]) * (1 - turned[1]) + way * (turned[0] * ends[0].slope * (1 - turned[1]) - turned[1] * ends[1].slope * (1 - turned[0]))
    })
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
      const inside = Math.min(from === 0 ? FAR : x + lower - from, to === length ? FAR : to - x - lower)
      rooted = Math.max(rooted, to - from > 2 ? smoothstep(-0.6 * edge.width, s.pitch * 0.2, inside) * clamp((to - from) / 8, 0, 1) : 0)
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
        const free = clearance(edge, point(across, mix(b0, b1, q / 3)), root, across, side)
        const here = u + (l * q) / 3
        if (last && last.free > 0 && free < 0) reach = Math.min(reach, mix(last.here, here, last.free / (last.free - free)))
        reach = Math.min(reach, here + s.steepness * Math.max(0, free))
        last = { free, here }
      }
      u += l
    }
    let left = (Math.min(u, reach) - s.pitch / 4) * share + lead
    if (left <= lead) return
    const thickness = stub * weight * clamp((left - lead) / 6, 0, 1)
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

  const chains = new Map()
  const chainOf = (face) => {
    if (chains.has(face)) return chains.get(face)
    const { ring, swing } = face
    const [p, q] = [minus(ring[2], ring[0]), minus(ring[3], ring[1])]
    const direction = Math.hypot(...p) > Math.hypot(...q) ? p : q
    const levels = ring.map((v) => dot(v, direction))
    const ends = [levels.indexOf(Math.min(...levels)), levels.indexOf(Math.max(...levels))].sort((a, b) => a - b)
    const walk = (step) => { const out = [ends[0]]; while (out.at(-1) !== ends[1]) out.push((out.at(-1) + step + 4) % 4); return out }
    const spans = [1, -1].flatMap((step) => {
      const path = walk(step)
      const runs = path.slice(1).map((to, n) => {
        const run = edges.find((e) => (same(e.tail, ring[path[n]]) && same(e.hub, ring[to])) || (same(e.hub, ring[path[n]]) && same(e.tail, ring[to])))
        const ends = run?.sides.find(({ fold }) => fold === face)?.ends.map(({ step }) => step - 0.5 * s.pitch) ?? [0, 0]
        if (run && !same(run.tail, ring[path[n]])) ends.reverse()
        const length = Math.hypot(...minus(ring[to], ring[path[n]]))
        const squeeze = Math.min(1, Math.max(0, length - s.pitch) / (ends[0] + ends[1] + 1e-9))
        return { run, length, skipped: ends.map((v) => v * squeeze) }
      })
      const corners = [0]
      for (const { length, skipped } of runs) corners.push(corners.at(-1) + length - skipped[0] - skipped[1])
      const seams = path.slice(1).map((to, n) => {
        const [start, end] = [corners[n], corners[n + 1]]
        const { run } = runs[n]
        if (!run) return (start + end) / 2
        const margin = Math.min((SPREAD + 1) * s.pitch, (end - start) / 2)
        const share = (1 + Math.abs(lean[run.i])) / 2
        return mix(start + margin, end - margin, same(run.tail, ring[path[n]]) ? 1 - share : share)
      })
      const strokes = layout(corners, seams, swing, s.pitch)
      return path.slice(1).map((to, n) => ({ from: ring[path[n]], to: ring[to], start: corners[n], end: corners[n + 1], skipped: runs[n].skipped, strokes }))
    })
    chains.set(face, spans)
    return spans
  }
  for (const edge of edges) for (const flank of edge.sides) {
    const span = chainOf(flank.fold).find(({ from, to }) => (same(from, edge.tail) && same(to, edge.hub)) || (same(from, edge.hub) && same(to, edge.tail)))
    const forward = same(span.from, edge.tail)
    for (const { x, weight } of span.strokes) {
      if (x <= span.start || x >= span.end) continue
      const local = forward ? x - span.start + span.skipped[0] : span.end - x + span.skipped[1]
      barb(edge, local, flank, weight * clamp(Math.min(x - span.start, span.end - x) / 2, 0, 1))
    }
  }
  return { outside, capsules, edges, lean, open: faces.map(({ open }) => open), thickness: faces.map(({ thickness, seen }) => (seen ? thickness : -thickness)) }
}
