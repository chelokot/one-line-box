import { clamp, mix, smoothstep, cross2 } from './vector.js'
import { cornerOf, dot, minus, spot } from './frame.js'

export const bendEdges = ({ at, faceAt, edges }, s) => {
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
      edge.sides = [{ side: shown === j ? inward(j, k, tk) : inward(k, j, tj), beds: fj.seen ? [fj, fk] : [fk, fj] }]
      for (const turn of [1, -1]) edge.skews[turn] = [skewOf(edge, hidden, -turn), skewOf(edge, shown, turn)]
    } else {
      edge.sides = [{ side: inward(j, k, tk), into: j, plane: k, beds: [fj] }, { side: inward(k, j, tj), into: k, plane: j, beds: [fk] }]
      for (const { side, into, plane } of edge.sides) edge.skews[side] = [skewOf(edge, into, -side), skewOf(edge, plane, side)]
      for (const side of [1, -1]) edge.skews[side] ??= [...edge.skews[-side]].reverse()
    }
    for (const side of [1, -1]) {
      const [inner, outer] = edge.skews[side]
      const [hook, tilt] = [(inner + outer) / 2, (outer - inner) / 2]
      const bent = s.hook * Math.tanh(4 * hook) + (1 - s.hook) * hook
      edge.skews[side] = [bent - tilt * (1 - s.upright), bent + tilt * (1 - s.upright)]
    }
  }

  const wheelOf = (face, edge) => {
    const lengthwise = edge.i === face.j
    const t = lengthwise ? (edge.j === face.k ? edge.tj : edge.tk) : (edge.j === face.j ? edge.tj : edge.tk)
    return lengthwise ? -t : t
  }
  const shared = (edge, other) => [edge.fj, edge.fk].find((face) => face === other.fj || face === other.fk)
  const cornersOf = (edge) => [-1, 1].map((t) => cornerOf(edge, t))
  const meeting = (edge, other) => [-1, 1].find((t) => cornersOf(other).includes(cornerOf(edge, t)))
  for (const edge of edges) edge.ties = new Map(edges.filter((other) => other !== edge).map((other) => [other, { face: shared(edge, other), end: meeting(edge, other), sharp: smoothstep(0.8, 0.45, Math.abs(cross2(edge.direction, other.direction))) }]))
  const look = ({ seen, thickness }) => (seen ? 1 : -1) * smoothstep(0, s.turn, thickness)
  const beyondOf = (edge, face) => (edge.fj === face ? edge.fk : edge.fj)
  const dominance = (edge, other, face) => clamp(look(beyondOf(edge, face)) - look(beyondOf(other, face)), -1, 1)

  const same = (p, q) => Math.abs(p[0] - q[0]) + Math.abs(p[1] - q[1]) < 1e-6
  const cornerAt = (edge, end, side, face) => {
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
    const margin = ((other?.width ?? 0) + s.gap + s.brim) / Math.max(b, 0.25)
    const reach = Math.max(...[[0, inner], [1, 0], [2, arm]].map(([beams, shift]) => Math.min(edge.width + beams * edge.beam, 0.5 * l * b) * slope - shift * edge.beam))
    const calm = smoothstep(15, 60, face.thickness)
    const won = other ? dominance(edge, other, face) : 1
    const half = clamp((1 + a) / Math.max(b, 0.1), 0, 2)
    const held = 1 + Math.min(0, won)
    const wins = Math.max(0, won)
    const met = Math.max(0.5 * edge.pitch, (edge.width + edge.beam) * half)
    const marched = mix(0.5 * edge.pitch, clamp(margin + reach, 0.5 * edge.pitch, s.blunt * edge.pitch), calm)
    return { held, turned: [held * calm * (1 - wins), held * calm], bend: [-inward * half, inward * mix(half, arm, wins)], step: held * mix(met, marched, wins) }
  }
  for (const edge of edges) for (const flank of edge.sides) {
    flank.ends = [-edge.heading, edge.heading].map((end) => {
      const near = (1 + look(faceAt(edge.i, end))) / 2
      const wide = flank.beds.map((bed) => Math.max(1e-6, Math.abs(look(bed))))
      const weights = flank.beds.length > 1 ? [near, 1 - near].map((share, n) => wide[n] * (share + (1 - share) * (1 - wide[1 - n]))) : [1]
      const total = weights.reduce((sum, weight) => sum + weight)
      const shares = weights.map((weight) => weight / total)
      const corners = flank.beds.map((bed, n) => ({ share: shares[n], ...cornerAt(edge, end, flank.side, bed) }))
      const blend = (value) => corners.reduce((sum, corner) => sum + corner.share * value(corner), 0)
      const turned = [0, 1].map((half) => blend((corner) => corner.turned[half]))
      return { veil: flank.beds.reduce((sum, bed, n) => sum + (bed.seen ? 0 : shares[n]), 0), held: blend(({ held }) => held), step: blend(({ step }) => step), turned, bend: [0, 1].map((half) => (turned[half] ? blend((corner) => corner.turned[half] * corner.bend[half]) / turned[half] : 0)) }
    })
    const steps = flank.ends.map(({ step }) => step)
    const squeeze = Math.min(1, edge.length / (steps[0] + steps[1] || 1))
    flank.span = [steps[0] * squeeze, edge.length - steps[1] * squeeze]
  }
  const drift = (edge, x, voice) => {
    const phase = edge.i * 2.1 + edge.tj * 1.3 + edge.tk * 0.7 + voice * edge.heading * 2.9
    const place = edge.heading * ((2 * x) / edge.length - 1) * s.half[edge.i]
    return (Math.sin(place / 13 + phase) + Math.sin(place / 31 + 1.7 * phase) + Math.sin(place / 7.3 - phase)) / 3
  }
  const bendAt = (edge, x, { side, ends }) => {
    const fade = ends.map(({ step }, n) => 1 - smoothstep(0, s.fan * edge.pitch, (n ? edge.length - x : x) - step))
    return [0, 1].map((half) => ends.reduce((skew, { bend, turned }, n) => mix(skew, bend[half], turned[half] * fade[n]), edge.skews[side][half] + edge.heading * s.wander * drift(edge, x, side * (1 + half))))
  }
  return { wheelOf, dominance, drift, bendAt }
}
