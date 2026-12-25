import { clamp, mix, mixPoint, smoothstep } from './vector.js'
import { FAR, along, beside, distanceTo, dot, minus, shareOf } from './frame.js'

const LEAD = 3
const SLICES = 60

export const layStrokes = ({ edges, outside }, { wheelOf, dominance, drift, bendAt }, { roomOn, lidded, tipGap }, { add, born }, s) => {
  const opened = ({ beds }) => Math.max(...beds.map(({ open }) => open))
  const behind = (edge, other, p, side) => Math.max(0, -side * dot(minus(along(other, shareOf(other, p)), edge.tail), edge.normal))
  const clearance = (edge, beds, p, height, side) => {
    if (height < edge.width) return FAR
    let c = 2.5 * (edge.kind === 'rim' ? 2 - outside(...p) - Math.min(0.9 * height, s.gap - 1) : -outside(...p) - edge.cap - s.rim)
    const own = Math.max(0, height - edge.width)
    for (const other of edges) {
      if (other === edge) continue
      if (edge.kind === 'front' && other.kind === 'back') {
        for (const { from, to } of other.pieces) c = Math.min(c, 2.5 * (Math.hypot(...minus(p, along(other, clamp(dot(minus(p, other.tail), other.direction), from, to)))) - other.width - edge.cap - s.wall))
        continue
      }
      if (edge.kind === 'back' && other.kind === 'front') {
        c = Math.min(c, distanceTo(other, p) - lidded(other) - s.gap + behind(edge, other, p, side))
        continue
      }
      const { face, end, sharp } = edge.ties.get(other)
      if (face && end === undefined && !beds.includes(face)) continue
      const free = distanceTo(other, p) - other.width - s.gap
      const both = Math.min(edge.firm, other.firm)
      const short = Math.min(s.wobble - own, free)
      let value = end === undefined ? mix(free, 6 * (free + 3.5), both) : 6 * (free + s.gap + 3)
      if (beds.includes(face)) {
        const share = mix(0.5, 0.5 + 0.3 * wheelOf(face, edge), smoothstep(4.4 * s.beam, 2.4 * s.beam, face.thickness))
        const won = dominance(edge, other, face)
        const [ahead, level, back] = [6 * (free + 1.5 - 7 * sharp), 3 * (free + s.gap + 2 - 11 * sharp - own), short].map((room, n) => (n ? Math.max(6 * (free - 2 - 2 * other.beam), room) : room))
        const within = end === undefined ? 2 * (free * share - (own + 2) * (1 - share)) : won > 0 ? mix(level, ahead, won) : mix(level, back, -won)
        value = mix(value, within, face.open)
      }
      if (value < c) c = Math.min(c, value + 10 * behind(edge, other, p, side))
    }
    return c
  }

  const looseness = (edge, x) => (edge.kind === 'front' ? Math.min(1, ...edge.knots.map(({ from, to }) => smoothstep(edge.pitch, 3 * edge.pitch, Math.max(from - x, x - to)))) : 1)
  const chevron = (edge, x, flank) => {
    const beam = edge.beam * (1 + 0.5 * s.wander * looseness(edge, x) * drift(edge, x, 3 * flank.side))
    const [inner, outer] = bendAt(edge, x, flank)
    const lead = edge.kind === 'rim' ? LEAD : 0
    const lid = 2 * s.lid
    const knots = [[-lead, beam * inner], [edge.width, beam * inner], [edge.width + beam, 0], [edge.width + 2 * beam, beam * outer], [edge.width + 2 * beam + lid, (beam + lid) * outer]]
    const spans = knots.slice(1).map(([a, b], n) => Math.hypot(a - knots[n][0], b - knots[n][1]))
    const point = ([across, shift]) => beside(edge, flank.side, x + shift, across)
    return { knots, spans, point, root: point([0, beam * inner]), base: spans[0], tip: spans[0] + spans[1] + spans[2] }
  }
  const reachOf = (edge, { side, beds }, { knots, spans, point, tip }) => {
    let reach = tip
    let last = null
    let u = 0
    for (let n = 0; n < 3; n++) {
      for (let q = n ? 1 : 0; q <= 3; q++) {
        const [across, shift] = mixPoint(knots[n], knots[n + 1], q / 3)
        const free = clearance(edge, beds, point([across, shift]), across, side)
        const here = u + (spans[n] * q) / 3
        if (last && last.free > 0 && free < 0) reach = Math.min(reach, mix(last.here, here, last.free / (last.free - free)))
        reach = Math.min(reach, here + s.steepness * Math.max(0, free))
        last = { free, here }
      }
      u += spans[n]
    }
    return reach
  }
  const draw = (edge, { knots, spans, point }, from, to, grown) => {
    if (to <= from || grown <= 0) return
    const radii = spans.map((l, n) => born((edge.pitch / 4) * (l ? (knots[n + 1][0] - knots[n][0]) / l : 1), grown))
    const joints = [radii[0], ...radii.slice(1).map((r, n) => (r + radii[n]) / 2), radii.at(-1)]
    let u = 0
    spans.forEach((l, n) => {
      const [a, b] = [from, to].map((t) => clamp((t - u) / (l || 1), 0, 1))
      if (b > a) add(...[a, b].map((t) => point(mixPoint(knots[n], knots[n + 1], t))), mix(joints[n], joints[n + 1], a), mix(joints[n], joints[n + 1], b), `${edge.name} barb`)
      u += l
    })
  }
  const lowered = (edge, x, flank) => {
    if (edge.kind !== 'front') return 0
    const top = x + edge.beam * bendAt(edge, x, flank)[1]
    return Math.max(0, ...edge.knots.map(({ lids }) => lids.get(flank.side)).filter(({ weight }) => weight > 0).map(({ weight, span }) => s.wall * weight * smoothstep(3.5 * edge.cap, 1.5 * edge.cap, Math.max(span[0] - top, top - span[1]))))
  }
  const stroke = (edge, x, flank, weight) => {
    const shown = weight * opened(flank) * smoothstep(0, 4, Math.min(x, edge.length - x))
    if (shown <= 0) return
    const shape = chevron(edge, x, flank)
    const rim = edge.kind === 'rim'
    const start = rim ? LEAD : 0
    const rooted = rim ? smoothstep(-LEAD, -0.5, outside(...shape.root)) : 1
    const left = (Math.min(reachOf(edge, flank, shape), shape.tip - lowered(edge, x, flank)) - start - edge.pitch / 4) * shown * rooted
    draw(edge, shape, 0, start + left, shown * clamp(left / 6, 0, 1))
  }
  const facing = (edge, x, flank, weight, link) => {
    const shape = chevron(edge, x, flank)
    const { tip } = shape
    const reach = reachOf(edge, flank, shape)
    const shown = weight * opened(flank)
    const end = Math.min(reach, tip - tipGap(link)) - edge.cap
    draw(edge, shape, 0, end * shown, shown * clamp((end * shown) / 6, 0, 1))
  }
  const hanging = (edge, x, flank, weight) => {
    const shape = chevron(edge, x, flank)
    const { base, tip, spans } = shape
    const shown = weight * opened(flank) * smoothstep(tip - 6, tip - 1, reachOf(edge, flank, shape))
    const top = tip + spans[3] / 2
    draw(edge, shape, mix(top, base + edge.cap + 2 * s.wall, shown), top, clamp(3 * shown, 0, 1))
  }
  const rulerOf = (edge, flank) => {
    const [from, to] = flank.span
    const slice = (to - from) / SLICES
    const bends = Array.from({ length: SLICES + 1 }, (_, n) => bendAt(edge, from + n * slice, flank))
    const passed = [0]
    for (let n = 0; n < SLICES; n++) {
      const density = [0, 1].map((half) => {
        const [before, after] = [bends[n][half], bends[n + 1][half]]
        return clamp(1 + (s.spread * edge.beam * (after - before)) / slice, 0.4, 2) / Math.hypot(1, (s.lean * (before + after)) / 2)
      })
      passed.push(passed[n] + (slice * (density[0] + density[1])) / (2 * edge.pitch))
    }
    const whole = passed[SLICES]
    const flip = (count) => (edge.heading > 0 ? count : whole - count)
    const countAt = (x) => {
      const n = clamp(Math.floor((x - from) / slice), 0, SLICES - 1)
      return flip(mix(passed[n], passed[n + 1], (x - from) / slice - n))
    }
    const placeOf = (count) => {
      const sought = flip(count)
      const n = clamp(passed.findIndex((p) => p >= sought - 1e-9), 1, SLICES)
      return from + slice * (n - 1 + (sought - passed[n - 1]) / (passed[n] - passed[n - 1]))
    }
    return { countAt, placeOf }
  }
  const spread = ({ countAt, placeOf }, ends, pen) => {
    const [low, high] = ends.map(({ x, held }) => ({ count: countAt(x), held })).sort((p, q) => p.count - q.count)
    const [first, last] = [Math.ceil(low.count - 1e-6), Math.floor(high.count + 1e-6)]
    const [early, late] = [first - low.count, high.count - last].map((rest) => ({ born: smoothstep(0.2, 0.8, rest), rest }))
    const pull = ({ rest, born: grown }, steps) => (rest - grown) * Math.max(0, 1 - steps / s.ease)
    for (let n = first; n <= last; n++) {
      const count = n - low.held * pull(early, n - first) + high.held * pull(late, last - n)
      const weight = (n === first ? mix(early.born, 1, low.held) : 1) * (n === last ? mix(late.born, 1, high.held) : 1)
      if (Math.min(count - low.count, high.count - count) > 1e-3) pen(placeOf(count), weight)
    }
  }
  for (const edge of edges) for (const flank of edge.sides) {
    const { span: [first, last], ends: [near, far] } = flank
    if (last <= first) continue
    const ruler = rulerOf(edge, flank)
    const inset = edge.kind === 'back' ? s.lid + s.gap + edge.cap : edge.cap
    const pieces = edge.kind === 'rim' ? [{ from: 0, to: edge.length }] : edge.pieces
    for (const { from, to } of pieces) {
      const grown = smoothstep(2, 14, Math.min(last, to) - Math.max(first, from))
      const ends = [from === 0 ? { x: first, held: near.held } : { x: from + inset, held: 1, link: edge.knots.find((knot) => knot.to === from), side: 'after' }, to === edge.length ? { x: last, held: far.held } : { x: to - inset, held: 1, link: edge.knots.find((knot) => knot.from === to), side: 'before' }]
      if (grown === 0) continue
      const middle = (ends[0].x + ends[1].x) / 2
      const [a, b] = ends.map(({ x }, n) => clamp(n ? Math.max(x, middle) : Math.min(x, middle), first, last))
      ends.forEach(({ held, link, side }, n) => {
        const x = n ? b : a
        if (edge.kind === 'front' && link) facing(edge, x, flank, grown * link.grown, link.lids.get(flank.side)[side])
        else stroke(edge, x, flank, grown * held)
      })
      spread(ruler, [{ x: a, held: ends[0].held }, { x: b, held: ends[1].held }], (x, weight) => stroke(edge, x, flank, grown * weight))
    }
    if (edge.kind === 'front') for (const { before, after, marks, lids, grown } of edge.knots) {
      const { weight } = lids.get(flank.side)
      if (weight === 0) continue
      const [a, b] = marks.map((x) => ruler.countAt(clamp(x, first, last)))
      const room = Math.abs(b - a)
      const inner = Math.max(1, Math.floor(room - 0.9))
      const steps = inner + 1 + smoothstep(inner + 1.5, inner + 1.9, room)
      for (const [near, far, flanked] of [[a, b, before], [b, a, after]]) {
        for (let n = flanked ? 1 : 0; n <= inner / 2 + 1; n++) hanging(edge, ruler.placeOf(mix(near, far, n / steps)), flank, weight * grown)
      }
    }
  }
}
