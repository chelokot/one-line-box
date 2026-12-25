import { clamp, mix, mixPoint, smoothstep, segmentDistance, cross2 } from './vector.js'

export const style = {
  pitch: 10.5,
  half: [199.5, 126, 157.5],
  camera: 2000,
  corridor: 5,
  beam: 9,
  frontGain: 0.8,
  backLoss: 1.6,
  closed: 24,
  open: 60,
  slit: 9.5,
  hub: 10,
  hubClosed: 16,
  gap: 5,
  skewSoftness: 0.45,
  wobble: 5,
  spare: 25,
  steepness: 5,
  first: 0.5,
  rank: [1, 2, 0],
}

const AXES = [0, 1, 2]
const dot = (p, q) => p[0] * q[0] + p[1] * q[1]
const FAR = 1e3
const NEAR = 24
const LEAD = 3
const convexHull = (points) => {
  const sorted = [...points].sort((p, q) => p[0] - q[0] || p[1] - q[1])
  const chain = (list) => list.reduce((out, p) => {
    while (out.length > 1 && cross2([out.at(-1)[0] - out.at(-2)[0], out.at(-1)[1] - out.at(-2)[1]], [p[0] - out.at(-1)[0], p[1] - out.at(-1)[1]]) <= 1e-9) out.pop()
    return [...out, p]
  }, []).slice(0, -1)
  return [...chain(sorted), ...chain(sorted.reverse())]
}

export const sceneAt = (m, s = style) => {
  const eye = AXES.map((i) => m[6 + i])
  const others = (i) => [(i + 1) % 3, (i + 2) % 3]
  const at = (c) => {
    const v = AXES.map((i) => c[i] * s.half[i])
    const zoom = s.camera / (s.camera - eye[0] * v[0] - eye[1] * v[1] - eye[2] * v[2])
    return [(m[0] * v[0] + m[1] * v[1] + m[2] * v[2]) * zoom, (m[3] * v[0] + m[4] * v[1] + m[5] * v[2]) * zoom]
  }
  const place = (i, along, tj, tk) => { const [j, k] = others(i); const c = [0, 0, 0]; c[i] = along; c[j] = tj; c[k] = tk; return at(c) }
  const minus = (p, q) => [p[0] - q[0], p[1] - q[1]]
  const faces = AXES.flatMap((i) => [1, -1].map((side) => {
    const [j, k] = others(i)
    const corner = (tj, tk) => place(i, side, tj, tk)
    const ring = [corner(-1, -1), corner(1, -1), corner(1, 1), corner(-1, 1)]
    const area = Math.abs(cross2(minus(ring[2], ring[0]), minus(ring[3], ring[1]))) / 2
    const extent = (Math.hypot(...minus(ring[1], ring[0])) + Math.hypot(...minus(ring[2], ring[1])) + Math.hypot(...minus(ring[3], ring[2])) + Math.hypot(...minus(ring[0], ring[3]))) / 2
    const thickness = (area / extent) * (side * eye[i] * s.camera > s.half[i] ? 1 : -1)
    return { i, side, ring, corner, thickness, facing: Math.sin((Math.PI / 2) * clamp(thickness / (s.closed * 0.95), -1, 1)), open: smoothstep(s.closed, s.open, Math.abs(thickness)) }
  }))
  const faceAt = (i, side) => faces[i * 2 + (side > 0 ? 0 : 1)]
  const lean = AXES.map((i) => (faceAt(i, 1).facing - faceAt(i, -1).facing) / 2)
  const sign = lean.map((v) => (v >= 0 ? 1 : -1))
  const open = AXES.map((i) => Math.min(faceAt(i, 1).open, faceAt(i, -1).open))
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

  const crossing = (i, side) => {
    const [j, k] = others(i)
    const a = place(i, -1, sign[j], sign[k])
    const b = place(i, 1, sign[j], sign[k])
    const r = [b[0] - a[0], b[1] - a[1]]
    let best = null
    for (const [n, o] of [[j, k], [k, j]]) {
      const c = [0, 0, 0]; c[i] = side; c[o] = -sign[o]; c[n] = -1
      const p = at(c); c[n] = 1
      const q = at(c)
      const d = [q[0] - p[0], q[1] - p[1]]
      const det = r[0] * d[1] - r[1] * d[0]
      if (Math.abs(det) < 1e-9) continue
      const w = ((p[0] - a[0]) * r[1] - (p[1] - a[1]) * r[0]) / det
      const u = ((p[0] - a[0]) * d[1] - (p[1] - a[1]) * d[0]) / det
      const t = clamp(w, 0, 1)
      const miss = Math.abs(w - t) + Math.abs(u - clamp(u, 0, 1))
      if (!best || miss < best.miss) best = { miss, point: [p[0] + d[0] * t, p[1] + d[1] * t] }
    }
    return best.point
  }
  const keptAt = ({ i, side, facing }) => {
    const [j, k] = others(i)
    const c = [0, 0, 0]
    c[i] = side; c[j] = lean[j]; c[k] = lean[k]
    if (facing > 0) return at(c)
    if (open[j] < open[k]) c[k] = -sign[k]
    else c[j] = -sign[j]
    return mixPoint(at(c), crossing(i, side), open[j] * open[k])
  }
  const windows = faces.filter(({ open: amount }) => amount < 1).map((face) => {
    const { i, ring, corner, facing } = face
    const [j, k] = others(i)
    const half = (p, q) => [(p[0] - q[0]) / 4, (p[1] - q[1]) / 4]
    const vj = half([ring[1][0] + ring[2][0], ring[1][1] + ring[2][1]], [ring[0][0] + ring[3][0], ring[0][1] + ring[3][1]])
    const vk = half([ring[2][0] + ring[3][0], ring[2][1] + ring[3][1]], [ring[0][0] + ring[1][0], ring[0][1] + ring[1][1]])
    const twist = lean[j] * lean[k]
    const d = [vj[0] - twist * vk[0], vj[1] - twist * vk[1]]
    const n = Math.hypot(...d)
    const along = [d[0] / n, d[1] / n]
    const levels = ring.map((p) => dot(p, along))
    const [least, most] = [Math.min(...levels), Math.max(...levels)]
    const kept = clamp(dot(keptAt(face), along), least, most)
    const hub = facing > 0 ? 1 : -1
    const near = corner(hub * sign[j], hub * sign[k])
    const inner = [[corner(-hub * sign[j], hub * sign[k]), lean[k]], [corner(hub * sign[j], -hub * sign[k]), lean[j]]].map(([end, v], n) => {
      const e = minus(end, near)
      const l = Math.hypot(...e)
      const opposite = minus(n ? corner(-hub * sign[j], hub * sign[k]) : corner(hub * sign[j], -hub * sign[k]), near)
      const flip = cross2(e, opposite) > 0 ? 1 : -1
      return { normal: [(-e[1] / l) * flip, (e[0] / l) * flip], near, spare: 60 * (1 - Math.abs(v)) }
    })
    return { planes: planesOf(ring), along, inner, slope: 3 * (1 - face.open ** 2), low: kept - face.open * (kept - least + s.spare), high: kept + face.open * (most - kept + s.spare) }
  })
  const hull = planesOf(convexHull([...faceAt(0, 1).ring, ...faceAt(0, -1).ring]))
  const beyond = (planes, x, y) => {
    let value = -FAR
    for (let n = 0; n < planes.length; n += 3) {
      const v = x * planes[n] + y * planes[n + 1] - planes[n + 2]
      if (v > value) value = v
    }
    return value
  }
  const outside = (x, y) => {
    let value = beyond(hull, x, y)
    if (value > NEAR) return value
    for (let n = 0; n < windows.length; n++) {
      const { planes, along, inner, slope, low, high } = windows[n]
      const depth = -beyond(planes, x, y)
      if (depth <= value) continue
      const u = x * along[0] + y * along[1]
      const [p, q] = inner
      const height = Math.min((x - p.near[0]) * p.normal[0] + (y - p.near[1]) * p.normal[1] + p.spare, (x - q.near[0]) * q.normal[0] + (y - q.near[1]) * q.normal[1] + q.spare)
      value = Math.max(value, Math.min(depth, 0.32 * (Math.max(low - u, u - high) + slope * height)))
    }
    return value
  }

  const edges = []
  for (const i of AXES) {
    const [j, k] = others(i)
    for (const tj of [1, -1]) for (const tk of [1, -1]) {
      const fj = faceAt(j, tj).facing
      const fk = faceAt(k, tk).facing
      const kind = fj > 0 && fk > 0 ? 'front' : fj < 0 && fk < 0 ? 'back' : 'rim'
      const hubSign = kind === 'back' ? -sign[i] : sign[i]
      const hub = place(i, hubSign, tj, tk)
      const tail = place(i, -hubSign, tj, tk)
      const length = Math.hypot(hub[0] - tail[0], hub[1] - tail[1])
      if (length < 1) continue
      const direction = [(hub[0] - tail[0]) / length, (hub[1] - tail[1]) / length]
      edges.push({ name: `${kind} ${'xyz'[i]}${tj > 0 ? '+' : '-'}${tk > 0 ? '+' : '-'}`, i, j, k, tj, tk, fj, fk, kind, hub, tail, length, direction, normal: [-direction[1], direction[0]], solid: Math.min(faceAt(j, tj).open, faceAt(k, tk).open) })
    }
  }
  const beamOf = ({ kind, solid }) => s.beam + (kind === 'front' ? s.frontGain : kind === 'back' ? -s.backLoss : 0) * solid
  const edgeAt = (i, tj, tk) => edges.find((e) => e.i === i && e.tj === tj && e.tk === tk)
  const fronts = edges.filter(({ kind }) => kind === 'front')
  const distanceTo = (edge, p) => segmentDistance(p[0], p[1], edge.hub[0], edge.hub[1], edge.tail[0], edge.tail[1])
  const along = (edge, fromTail) => [edge.tail[0] + edge.direction[0] * fromTail, edge.tail[1] + edge.direction[1] * fromTail]

  const capsules = []
  const corridor = (edge, from, to) => {
    if (to <= from) return
    const radius = s.corridor * clamp((to - from) / 8, 0, 1)
    capsules.push([...along(edge, from), ...along(edge, to), radius, radius, `${edge.name} corridor`])
  }
  const shade = (p) => {
    let c = FAR
    for (const front of fronts) c = Math.min(c, distanceTo(front, p) - (2 * s.corridor + 2 * beamOf(front) + s.gap))
    return c
  }
  const backs = edges.filter(({ kind }) => kind === 'back')
  for (const edge of backs) {
    const steps = Math.ceil(edge.length / 3)
    const samples = Array.from({ length: steps + 1 }, (_, n) => shade(along(edge, (edge.length * n) / steps)))
    const u = (n) => (edge.length * n) / steps
    const advance = (list) => list.reduce((reach, c, n) => {
      const before = n ? list[n - 1] : c
      const stop = before > 0 && c < 0 ? mix(u(n - 1), u(n), before / (before - c)) : FAR
      return Math.min(reach, stop, u(n) + s.steepness * Math.max(0, c))
    }, edge.length)
    edge.outer = advance(samples)
    edge.surplus = Math.min(...samples.map((c, n) => u(n) + s.steepness * c)) - edge.length
    edge.inner = advance([...samples].reverse())
    edge.middle = s.steepness * Math.max(0, samples[Math.floor(steps / 2)])
  }
  if (backs.length) {
    const far = at(sign.map((v) => -v))
    const attached = Math.max(3 * Math.max(0, ...backs.map(({ surplus }) => surplus)), FAR * smoothstep(-2.5, -0.2, outside(...far)))
    for (const edge of backs) {
      const amount = Math.abs(lean[edge.i])
      const half = Math.min(edge.length / 2 - s.slit, edge.middle)
      const clear = 1 - open[edge.i]
      const outer = edge.outer * open[edge.i]
      const inner = Math.min(edge.inner, attached, edge.length - clear * (2 * s.corridor + 2 * s.beam + s.gap))
      edge.pieces = [[0, mix(half, outer, amount)], [edge.length - mix(half, inner, amount), edge.length]]
    }
  }
  for (const edge of fronts) {
    const amount = Math.abs(lean[edge.i])
    const centre = ((1 + amount) / 2) * edge.length
    const band = mix(s.slit, mix(s.hubClosed, s.hub, open[edge.i]), amount)
    edge.pieces = [[0, centre - band], [centre + band, edge.length]]
  }
  for (const edge of edges) if (edge.pieces) {
    for (const [from, to] of edge.pieces) corridor(edge, from, to)
    edge.lanes = edge.pieces.filter(([from, to]) => to > from).map(([from, to]) => ({ ends: [...along(edge, from), ...along(edge, to)], length: to - from }))
  }

  const behind = (edge, other, p, side) => {
    const w = clamp((p[0] - other.tail[0]) * other.direction[0] + (p[1] - other.tail[1]) * other.direction[1], 0, other.length)
    const near = along(other, w)
    return Math.max(0, -side * ((near[0] - edge.tail[0]) * edge.normal[0] + (near[1] - edge.tail[1]) * edge.normal[1]))
  }
  const authority = (edge, other) => {
    if (edge.kind === 'rim' || other.kind === 'rim') return edge.kind === other.kind ? 0.5 : edge.kind === 'rim' ? 0 : 1
    if (edge.i === other.i) return 0.5
    const [mine, theirs] = [1 - edge.solid, 1 - other.solid]
    return mix(mix(s.rank[edge.i] > s.rank[other.i] ? 1 : 0, 0, mine * (1 - theirs)), 1, theirs * (1 - mine))
  }
  for (const edge of edges) if (edge.pieces) {
    const fold = Math.min(Math.abs(faceAt(edge.j, edge.tj).thickness), Math.abs(faceAt(edge.k, edge.tk).thickness))
    const filled = s.corridor * (1 - smoothstep(0.4 * s.closed, s.closed, fold))
    if (filled > 0) capsules.push([...edge.tail, ...edge.hub, filled, filled, `${edge.name} outline`])
  }
  const past = (edge, p) => {
    const q = [p[0] - edge.tail[0], p[1] - edge.tail[1]]
    const across = dot(q, edge.normal)
    const side = across < 0 ? -1 : 1
    const start = edge.kind === 'rim' ? 0 : s.corridor
    const beam = beamOf(edge)
    const [inner, outer] = edge.skews[side]
    const w = clamp(Math.abs(across), start, start + 2 * beam) - start - beam
    const slant = w < 0 ? inner * Math.min(1, Math.abs(across) / beam) : outer
    const shifted = dot(q, edge.direction) - Math.abs(w) * slant
    const trim = edge.kind === 'front' ? edge.solid * Math.max(0, s.hub + beam * inner - 2) : 0
    return Math.max(-shifted, shifted - edge.length + trim) / Math.hypot(1, mix(slant, 0, 1 - Math.min(1, Math.abs(w) / beam)))
  }
  const clearance = (edge, p, height, side) => {
    if (height < 0) return FAR
    let c = 2.5 * (2 - outside(...p) - Math.min(0.9 * height, s.gap + 1))
    for (const other of edges) {
      if (other === edge) continue
      const d = distanceTo(other, p)
      const base = other.kind === 'rim' ? 0 : s.corridor
      const own = Math.max(0, height - (edge.kind === 'rim' ? 0 : s.corridor))
      const right = authority(edge, other)
      const taken = Math.min(2 * beamOf(other), own * Math.exp(8 * (0.5 - right)))
      const beyond = right < 0.5 ? (1 - 2 * right) * Math.max(0, past(other, p)) : 0
      const equal = Math.max(d - base - s.gap - Math.max(taken - beyond, s.wobble * right), Math.min(s.wobble * (1 - right) - own, d - base - s.gap))
      const both = Math.min(edge.solid, other.solid)
      let value = equal
      if (edge.kind === 'back' && other.kind === 'front') value = mix(equal, d - (s.corridor + 2 * beamOf(other) + s.gap + s.pitch / 4), both)
      if (edge.kind === 'front' && other.kind === 'back') {
        let apart = FAR
        for (const { ends, length } of other.lanes) apart = Math.min(apart, segmentDistance(...p, ...ends) - s.corridor - s.gap + 1 + 8 * Math.max(0, 8 - length))
        value = mix(equal, apart, both)
      }
      if (value < c) c = Math.min(c, value + 10 * behind(edge, other, p, side))
    }
    return c
  }
  const towards = (edge, n) => {
    const c = [0, 0, 0]
    c[edge.j] = edge.tj
    c[edge.k] = edge.tk
    const p = at(c)
    const t = c[n]
    c[n] = t * 0.9
    const q = at(c)
    return [((p[0] - q[0]) * t * 10) / s.half[n], ((p[1] - q[1]) * t * 10) / s.half[n]]
  }
  const skewOf = (edge, n, side) => {
    const axis = towards(edge, n)
    const a = dot(axis, edge.direction)
    const c = dot(axis, edge.normal)
    const total = a * a + c * c
    return (side * a * c) / (c * c + (s.skewSoftness / 2) * total + 0.015)
  }
  for (const edge of edges) {
    const { i, j, k } = edge
    edge.skews = {}
    if (edge.kind === 'rim') {
      const [front, back] = edge.fj > 0 ? [j, k] : [k, j]
      for (const side of [1, -1]) edge.skews[side] = [skewOf(edge, back, -side), skewOf(edge, front, side)]
      continue
    }
    for (const [face, inPlane, t] of [[j, k, edge.tk], [k, j, edge.tj]]) {
      const side = Math.sign(-t * dot(towards(edge, inPlane), edge.normal)) || 1
      edge.skews[side] = [skewOf(edge, face, -side), skewOf(edge, inPlane, side)]
    }
    for (const side of [1, -1]) edge.skews[side] ??= [...edge.skews[-side]].reverse()
  }
  const barb = (edge, x, side, inAxis, outAxis, weight) => {
    if (weight <= 0) return
    const rim = edge.kind === 'rim'
    const start = rim ? 0 : s.corridor
    const beam = beamOf(edge)
    const lower = beam * skewOf(edge, inAxis, -side)
    const upper = beam * skewOf(edge, outAxis, side)
    const point = (across, shift) => [
      edge.tail[0] + edge.direction[0] * (x + shift) + edge.normal[0] * side * across,
      edge.tail[1] + edge.direction[1] * (x + shift) + edge.normal[1] * side * across,
    ]
    const knots = [[0, lower], [start, lower], [start + beam, 0], [start + 2 * beam, upper]]
    const root = point(0, lower)
    const lead = rim ? LEAD : 0
    knots[0][0] = -lead
    let rooted = smoothstep(rim ? -LEAD : -1, rim ? -0.5 : -0.2, outside(...root))
    if (edge.pieces) for (const [from, to] of edge.pieces) rooted = Math.max(rooted, smoothstep(0, s.pitch * 0.4, Math.min(to - x - lower + (from === 0 ? 0 : FAR), x + lower - from + (from === 0 ? FAR : 0))))
    const share = weight * rooted
    if (share <= 0) return
    let u = -lead
    let reach = FAR
    let last = null
    const total = knots.slice(1).reduce((sum, [a, b], n) => sum + Math.hypot(a - knots[n][0], b - knots[n][1]), 0)
    for (let n = 0; n < 3; n++) {
      const [a0, b0] = knots[n]
      const [a1, b1] = knots[n + 1]
      const l = Math.hypot(a1 - a0, b1 - b0)
      for (let q = n ? 1 : 0; q <= 3; q++) {
        const across = mix(a0, a1, q / 3)
        const free = clearance(edge, point(across, mix(b0, b1, q / 3)), across, side)
        const here = u + (l * q) / 3
        if (last && last.free > 0 && free < 0) reach = Math.min(reach, mix(last.here, here, last.free / (last.free - free)))
        reach = Math.min(reach, here + s.steepness * Math.max(0, free))
        last = { free, here }
      }
      u += l
    }
    let left = (Math.min(total, reach) - s.pitch / 4) * share + lead
    if (left <= lead) return
    const thickness = (s.pitch / 4) * clamp((left - lead) / 6, 0, 1)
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
  const row = (edge, side, inAxis, outAxis, foreign, shift) => {
    const free = (room) => clamp(room / (s.pitch / 3), 0, 1)
    for (let x = s.first * s.pitch; x < edge.length - shift; x += s.pitch) barb(edge, x, side, inAxis, outAxis, free(edge.length - shift - s.pitch * 0.4 - x))
    for (let x = s.first * s.pitch - foreign; x < shift; x += s.pitch) if (x > 0) barb(edge, edge.length - x, side, inAxis, outAxis, free(shift - s.pitch / 2 - x))
  }
  for (const edge of edges) {
    const { i, j, k, tj, tk } = edge
    edge.middleRow = (side, inAxis, outAxis) => {
      const count = Math.ceil(edge.length / 2 / s.pitch)
      for (let n = -count; n < count; n++) {
        const x = edge.length / 2 + (n + 0.5) * s.pitch
        if (x > 0 && x < edge.length) barb(edge, x, side, inAxis, outAxis, clamp(Math.min(x, edge.length - x) / (s.pitch / 3), 0, 1))
      }
    }
    if (edge.kind === 'rim') {
      const [front, back] = edge.fj > 0 ? [j, k] : [k, j]
      const inward = -(edge.fj > 0 ? tk : tj)
      const side = Math.sign(dot(towards(edge, front), edge.normal) * -(edge.fj > 0 ? tj : tk)) || inward
      edge.middleRow(side, back, front)
      continue
    }
    for (const [face, inPlane, t] of [[j, k, tk], [k, j, tj]]) {
      const side = Math.sign(-t * dot(towards(edge, inPlane), edge.normal)) || 1
      const hubSide = edge.kind === 'back' ? -sign[i] : sign[i]
      const [a, b] = others(face)
      const next = edgeAt(face, a === i ? hubSide : t, b === i ? hubSide : t)
      const foreign = (next?.length ?? 0) * open[i]
      const pull = Math.abs(lean[i]) * (1 - (1 - Math.abs(faceAt(inPlane, t).facing)) * Math.max(0, (edge.length - foreign) / edge.length))
      row(edge, side, face, inPlane, foreign, ((1 - pull) / 2) * edge.length)
    }
  }
  return { outside, capsules, edges, open, lean, thickness: faces.map(({ thickness }) => thickness) }
}
