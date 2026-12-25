import { clamp, mix, smoothstep, segmentDistance } from './vector.js'

export const style = {
  pitch: 10.5,
  half: [199.5, 126, 157.5],
  corridor: 5,
  beam: 9,
  frontGain: 0.8,
  backLoss: 1.6,
  closed: 22,
  open: 42,
  slit: 9.5,
  hub: 12,
  hubClosed: 17.5,
  gap: 5,
  skewSoftness: 0.45,
  wobble: 5,
  steepness: 5,
  first: 0.5,
  rank: [1, 2, 0],
}

const AXES = [0, 1, 2]
const dot = (p, q) => p[0] * q[0] + p[1] * q[1]
const FAR = 1e3

export const sceneAt = (m, s = style) => {
  const eye = AXES.map((i) => m[6 + i])
  const axis = AXES.map((i) => [m[i], m[3 + i]])
  const size = axis.map((v) => Math.hypot(...v))
  const L = AXES.map((i) => 2 * s.half[i] * size[i])
  const others = (i) => [(i + 1) % 3, (i + 2) % 3]
  const sign = eye.map((e) => (e >= 0 ? 1 : -1))
  const thickness = AXES.map((i) => { const [j, k] = others(i); return (4 * eye[i] * s.half[j] * s.half[k]) / (L[j] + L[k]) })
  const lean = thickness.map((t) => Math.sin((Math.PI / 2) * clamp(t / (s.closed * 0.95), -1, 1)))
  const open = thickness.map((t) => smoothstep(s.closed, s.open, Math.abs(t)))
  const at = (c) => [
    axis[0][0] * c[0] * s.half[0] + axis[1][0] * c[1] * s.half[1] + axis[2][0] * c[2] * s.half[2],
    axis[0][1] * c[0] * s.half[0] + axis[1][1] * c[1] * s.half[1] + axis[2][1] * c[2] * s.half[2],
  ]
  const place = (i, along, tj, tk) => { const [j, k] = others(i); const c = [0, 0, 0]; c[i] = along; c[j] = tj; c[k] = tk; return at(c) }

  const crossing = (i) => {
    const [j, k] = others(i)
    const a = place(i, -1, sign[j], sign[k])
    const b = place(i, 1, sign[j], sign[k])
    const r = [b[0] - a[0], b[1] - a[1]]
    let best = null
    for (const [n, o] of [[j, k], [k, j]]) {
      const c = [0, 0, 0]; c[i] = -sign[i]; c[o] = -sign[o]; c[n] = -1
      const p = at(c); c[n] = 1
      const q = at(c)
      const d = [q[0] - p[0], q[1] - p[1]]
      const det = r[0] * d[1] - r[1] * d[0]
      if (Math.abs(det) < 1e-9) continue
      const w = ((p[0] - a[0]) * r[1] - (p[1] - a[1]) * r[0]) / det
      const t = clamp(w, 0, 1)
      if (!best || Math.abs(w - t) < best.miss) best = { miss: Math.abs(w - t), point: [p[0] + d[0] * t, p[1] + d[1] * t] }
    }
    return best.point
  }
  const centres = AXES.map((i) => {
    const [j, k] = others(i)
    const front = place(i, sign[i], 0, 0)
    const c = [0, 0, 0]
    c[i] = sign[i]; c[j] = lean[j]; c[k] = lean[k]
    const near = at(c)
    c[i] = -sign[i]
    if (open[j] < open[k]) c[k] = -sign[k]
    else c[j] = -sign[j]
    const slit = at(c)
    const cross = crossing(i)
    const w = open[j] * open[k]
    return { front, near, far: [mix(slit[0], cross[0], w), mix(slit[1], cross[1], w)] }
  })
  const normals = AXES.map((i) => (size[i] > 1e-6 ? [-axis[i][1] / size[i], axis[i][0] / size[i]] : [0, 0]))
  const reachOf = (i, n) => Math.abs(dot(normals[i], axis[n])) * s.half[n]
  const span = AXES.map((i) => { const [j, k] = others(i); return { hull: reachOf(i, j) + reachOf(i, k), of: [reachOf(i, 0), reachOf(i, 1), reachOf(i, 2)] } })
  const faceDistance = (i, side, x, y) => {
    const [j, k] = others(i)
    const cx = x - side * centres[i].front[0]
    const cy = y - side * centres[i].front[1]
    return Math.max(Math.abs(cx * normals[j][0] + cy * normals[j][1]) - span[j].of[k], Math.abs(cx * normals[k][0] + cy * normals[k][1]) - span[k].of[j])
  }
  const windows = AXES.filter((i) => open[i] < 1).flatMap((i) => {
    const [j, k] = others(i)
    const twist = lean[j] * lean[k]
    const d = [axis[j][0] * s.half[j] - twist * axis[k][0] * s.half[k], axis[j][1] * s.half[j] - twist * axis[k][1] * s.half[k]]
    const n = Math.hypot(...d)
    const along = [d[0] / n, d[1] / n]
    const reach = Math.abs(dot(axis[j], along)) * s.half[j] + Math.abs(dot(axis[k], along)) * s.half[k]
    return [1, -1].map((side) => {
      const middle = side * dot(centres[i].front, along)
      const kept = clamp(dot(side > 0 ? centres[i].near : centres[i].far, along), middle - reach, middle + reach)
      const inner = [[j, k], [k, j]].map(([n, o]) => ({
        normal: normals[n].map((v) => v * (dot(normals[n], axis[o]) * side * sign[o] > 0 ? 1 : -1)),
        level: span[n].of[o] + 60 * (1 - Math.abs(lean[o])) + 0,
      }))
      return { i, side, along, inner, low: kept - open[i] * (kept - middle + reach), high: kept + open[i] * (middle + reach - kept) }
    })
  })
  const outside = (x, y) => {
    let value = -FAR
    for (const i of AXES) value = Math.max(value, Math.abs(x * normals[i][0] + y * normals[i][1]) - span[i].hull)
    for (const { i, side, along, inner, low, high } of windows) {
      const u = x * along[0] + y * along[1]
      const cx = x - side * centres[i].front[0]
      const cy = y - side * centres[i].front[1]
      const height = Math.min(...inner.map(({ normal, level }) => level - cx * normal[0] - cy * normal[1]))
      value = Math.max(value, Math.min(-faceDistance(i, side, x, y), 0.7 * (Math.max(low - u, u - high) + height)))
    }
    return value
  }

  const edges = []
  for (const i of AXES) {
    const [j, k] = others(i)
    for (const tj of [1, -1]) for (const tk of [1, -1]) {
      const fj = tj * sign[j]
      const fk = tk * sign[k]
      const kind = fj > 0 && fk > 0 ? 'front' : fj < 0 && fk < 0 ? 'back' : 'rim'
      const hubSign = kind === 'back' ? -sign[i] : sign[i]
      const hub = place(i, hubSign, tj, tk)
      const tail = place(i, -hubSign, tj, tk)
      const length = Math.hypot(hub[0] - tail[0], hub[1] - tail[1])
      if (length < 1) continue
      const direction = [(hub[0] - tail[0]) / length, (hub[1] - tail[1]) / length]
      edges.push({ i, j, k, tj, tk, fj, fk, kind, hub, tail, length, direction, normal: [-direction[1], direction[0]] })
    }
  }
  const beamOf = ({ kind, j, k }) => s.beam + (kind === 'front' ? s.frontGain : kind === 'back' ? -s.backLoss : 0) * Math.min(open[j], open[k])
  const fronts = edges.filter(({ kind }) => kind === 'front')
  const distanceTo = (edge, p) => segmentDistance(p[0], p[1], edge.hub[0], edge.hub[1], edge.tail[0], edge.tail[1])
  const along = (edge, fromTail) => [edge.tail[0] + edge.direction[0] * fromTail, edge.tail[1] + edge.direction[1] * fromTail]

  const capsules = []
  const corridor = (edge, from, to) => {
    if (to <= from) return
    const radius = s.corridor * clamp((to - from) / 8, 0, 1)
    capsules.push([...along(edge, from), ...along(edge, to), radius, radius])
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
      edge.pieces = [[0, mix(half, edge.outer, amount)], [edge.length - mix(half, Math.min(edge.inner, attached), amount), edge.length]]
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
  const folded = AXES.map((i) => 1 - open[i])
  const authority = (edge, other) => {
    if (edge.kind === 'rim' || other.kind === 'rim') return edge.kind === other.kind ? 0.5 : edge.kind === 'rim' ? 0 : 1
    if (edge.i === other.i) return 0.5
    const [mine, theirs] = [folded[edge.i], folded[other.i]]
    return mix(mix(s.rank[edge.i] > s.rank[other.i] ? 1 : 0, 1, mine * (1 - theirs)), 0, theirs * (1 - mine))
  }
  const past = (edge, p) => {
    const q = [p[0] - edge.tail[0], p[1] - edge.tail[1]]
    const across = dot(q, edge.normal)
    const side = across < 0 ? -1 : 1
    const start = edge.kind === 'rim' ? 0 : s.corridor
    const beam = beamOf(edge)
    const [inner, outer] = edge.skews[side]
    const w = clamp(Math.abs(across), start, start + 2 * beam) - start - beam
    const shifted = dot(q, edge.direction) - (w < 0 ? -w * inner : w * outer)
    return Math.max(-shifted, shifted - edge.length) / Math.hypot(1, w < 0 ? inner : outer)
  }
  const clearance = (edge, p, height, side) => {
    if (height < 0) return FAR
    let c = 10 * (1 - outside(...p) - Math.min(0.9 * height, s.gap))
    for (const other of edges) {
      if (other === edge) continue
      if (edge.kind === 'front' && other.kind === 'back') {
        for (const { ends, length } of other.lanes) c = Math.min(c, segmentDistance(...p, ...ends) - s.corridor - s.gap + 1 + 8 * Math.max(0, 8 - length))
        continue
      }
      const d = distanceTo(other, p)
      const base = other.kind === 'rim' ? 0 : s.corridor
      const own = Math.max(0, height - (edge.kind === 'rim' ? 0 : s.corridor))
      const right = authority(edge, other)
      const taken = Math.min(2 * beamOf(other), own * Math.exp(8 * (0.5 - right)))
      const beyond = right < 0.5 ? (1 - 2 * right) * Math.max(0, past(other, p)) : 0
      const equal = Math.max(d - base - s.gap - Math.max(taken - beyond, s.wobble * right), Math.min(s.wobble * (1 - right) - own, d - base - s.gap))
      let value = equal
      if (edge.kind === 'back' && other.kind === 'front') value = d - (s.corridor + 2 * beamOf(other) + s.gap + s.pitch / 4)
      if (value < c) c = Math.min(c, value + 10 * behind(edge, other, p, side))
    }
    return c
  }
  const skewOf = (edge, n, side) => {
    const a = dot(axis[n], edge.direction)
    const c = dot(axis[n], edge.normal)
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
      const side = Math.sign(-t * dot(axis[inPlane], edge.normal)) || 1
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
    if (rim) knots[0][0] = -3
    let rooted = smoothstep(-3, -0.5, outside(...root))
    if (edge.pieces) for (const [from, to] of edge.pieces) rooted = Math.max(rooted, smoothstep(-s.pitch * 0.2, s.pitch * 0.3, Math.min(to - x - lower + (from === 0 ? 0 : FAR), x + lower - from + (from === 0 ? FAR : 0))))
    const share = weight * rooted
    if (share <= 0) return
    let u = rim ? -3 : 0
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
    const tip = Math.min(total, reach) - s.pitch / 4
    let left = rim ? tip * share + 3 : start + (tip - start) * share
    if (left <= start + 0.2) return
    const thickness = (s.pitch / 4) * clamp((left - start) / 5, 0, 1)
    for (let n = 0; n < 3 && left > 0; n++) {
      const [a0, b0] = knots[n]
      const [a1, b1] = knots[n + 1]
      const l = Math.hypot(a1 - a0, b1 - b0)
      if (l === 0) continue
      const t = Math.min(1, left / l)
      const radius = (thickness * Math.abs(a1 - a0)) / l
      capsules.push([...point(a0, b0), ...point(mix(a0, a1, t), mix(b0, b1, t)), radius, radius])
      left -= l
    }
  }
  const row = (edge, side, inAxis, outAxis, foreign, shift) => {
    const free = (room) => clamp(room / (s.pitch / 3), 0, 1)
    for (let x = s.first * s.pitch; x < edge.length - shift; x += s.pitch) barb(edge, x, side, inAxis, outAxis, free(edge.length - shift - s.pitch / 2 - x))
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
      const side = Math.sign(dot(axis[front], edge.normal) * -(edge.fj > 0 ? tj : tk)) || inward
      edge.middleRow(side, back, front)
      continue
    }
    for (const [face, inPlane, t] of [[j, k, tk], [k, j, tj]]) {
      const side = Math.sign(-t * dot(axis[inPlane], edge.normal)) || 1
      const foreign = L[face] * open[i]
      const pull = Math.abs(lean[i]) * (1 - (1 - Math.abs(lean[inPlane])) * Math.max(0, (edge.length - foreign) / edge.length))
      row(edge, side, face, inPlane, foreign, ((1 - pull) / 2) * edge.length)
    }
  }
  return { outside, capsules, edges, open, lean, thickness }
}
