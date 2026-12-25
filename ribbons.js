import { clamp, mix, smoothstep } from './vector.js'
import { FAR, along, beside, cornerOf, distanceTo, dot, minus, shareOf } from './frame.js'
import { settle } from './links.js'

const SAMPLES = 120
const SIDES = [1, -1]
const SEA = 'sea'
const TIGHT = 1.5

export const layRibbons = ({ edges, fronts, backs, outside }, { bendAt }, { add, born }, s) => {
  const lidded = (front) => front.width + 2 * front.beam + s.lid
  const roomOn = {
    front: (front, p) => backs.reduce((room, back) => (front.i === back.i ? room : Math.min(room, distanceTo(back, p) - mix(-s.gap, back.width + s.knot * back.beam, Math.min(front.cut, back.cut)))), FAR),
    back: (back, p) => fronts.reduce((room, front) => Math.min(room, distanceTo(front, p) - lidded(front)), FAR),
  }
  for (const edge of edges) edge.cap = edge.pitch / 4
  const ribbons = [...fronts, ...backs]
  for (const edge of ribbons) {
    const xs = Array.from({ length: SAMPLES + 1 }, (_, n) => (edge.length * n) / SAMPLES)
    const room = xs.map((x) => roomOn[edge.kind](edge, along(edge, x)))
    const bounds = xs.slice(1).flatMap((x, n) => (room[n] > 0 === room[n + 1] > 0 ? [] : [mix(xs[n], x, room[n] / (room[n] - room[n + 1]))]))
    if (room[0] > 0) bounds.unshift(0)
    if (room.at(-1) > 0) bounds.push(edge.length)
    edge.pieces = Array.from({ length: bounds.length / 2 }, (_, n) => ({ edge, from: bounds[2 * n], to: bounds[2 * n + 1] }))
    const walls = [null, ...edge.pieces, null]
    edge.knots = walls.slice(1).map((after, n) => ({ before: walls[n], after, from: walls[n]?.to ?? 0, to: after?.from ?? edge.length })).filter(({ from, to }) => to > from)
    for (const knot of edge.knots) knot.lids = new Map(SIDES.map((side) => [side, { front: edge, side, knot, weight: 0, stops: [] }]))
  }

  const links = []
  const join = (a, b, weight, more) => { const link = { a, b, weight, ...more }; links.push(link); return link }
  for (const back of backs) for (const piece of back.pieces) for (const y of [piece.from, piece.to]) {
    if (y === 0 || y === back.length) continue
    const p = along(back, y)
    const front = fronts.reduce((best, other) => (distanceTo(other, p) - lidded(other) < distanceTo(best, p) - lidded(best) ? other : best))
    const x = shareOf(front, p)
    const under = front.pieces.find(({ from, to }) => from <= x && x <= to)
    if (under) join(piece, under, -12 - 0.05 * distanceTo(front, p) - (y === piece.to ? 8 : 0), { bridge: [p, along(front, x)], edge: back })
    if (front.i === back.i || front.knots.length === 0) continue
    const away = ({ from, to }) => Math.max(from - x, x - to)
    const knot = front.knots.reduce((best, other) => (away(other) < away(best) ? other : best))
    const lid = knot.lids.get(Math.sign(dot(minus(p, front.tail), front.normal)))
    const ending = piece.from > 0 && piece.to < back.length
    const near = smoothstep(3 * front.beam, front.beam, away(knot))
    if (near === 0) continue
    lid.weight = Math.max(lid.weight, (ending ? smoothstep(2, 12, piece.to - piece.from) : 1) * near)
    lid.stops.push(mix(clamp(x, knot.from, knot.to), x, near))
    join(piece, lid, 200 * (near - 0.7))
  }

  const rims = new Set(edges.filter(({ kind }) => kind === 'rim').flatMap((edge) => SIDES.map((end) => cornerOf(edge, end))))
  for (const edge of ribbons) {
    for (const [end, x] of [[-edge.heading, 0], [edge.heading, edge.length]]) {
      const corner = cornerOf(edge, end)
      const room = roomOn[edge.kind](edge, along(edge, x))
      const piece = x === 0 ? edge.pieces[0] : edge.pieces.at(-1)
      if (!piece) continue
      const touching = x === 0 ? piece.from === 0 : piece.to === edge.length
      if (touching) piece[x === 0 ? 'opening' : 'closing'] = join(piece, rims.has(corner) ? SEA : corner, rims.has(corner) ? 20 + 0.3 * edge.length : Math.min(1, room / 50) * (15 + 0.15 * (piece.to - piece.from)))
      else if (edge.kind === 'front' && !rims.has(corner)) join(piece, corner, -Math.min(4 + 0.02 * edge.length, -0.3 * room), { bridge: [along(edge, x === 0 ? piece.from : piece.to), along(edge, x)], edge })
    }
    for (const knot of edge.knots) {
      if (edge.kind === 'back') continue
      const { before, after, from, to, lids } = knot
      if (before && after) knot.through = join(before, after, -Math.min(3, (to - from) / 4) - 0.05 * Math.min(before.to - before.from, after.to - after.from))
      for (const lid of lids.values()) if (lid.weight > 0) {
        if (before) lid.before = join(lid, before, -6 - 0.03 * (before.to - before.from))
        if (after) lid.after = join(lid, after, -6 - 0.03 * (after.to - after.from))
      }
    }
    for (let n = 1; n < edge.knots.length; n++) for (const side of SIDES) {
      const [lid, next] = [edge.knots[n - 1], edge.knots[n]].map(({ lids }) => lids?.get(side))
      if (edge.kind === 'front' && lid.weight > 0 && next.weight > 0) join(lid, next, -(edge.knots[n].from - edge.knots[n - 1].to), { lids: [lid, next] })
    }
  }
  settle(links)
  const gapOf = ({ slack }) => clamp(-TIGHT * slack, -8, 8)

  for (const edge of ribbons) {
    const rounding = Math.max(0, edge.width - edge.cap)
    for (const piece of edge.pieces) {
      const retreat = (link, x, way) => {
        if (!link || link.slack === Infinity) return 0
        const deep = clamp(-outside(...along(edge, x + way * 12)) / 12, 0.3, 1)
        const base = link.b === SEA ? 0 : edge.width
        return Math.max(0, (base + edge.width + Math.min(s.wall, gapOf(link))) / (link.b === SEA ? deep : 1))
      }
      const [closed, shut] = [retreat(piece.opening, 0, 1), retreat(piece.closing, edge.length, -1)]
      const start = piece.from === 0 ? closed : piece.from + edge.cap
      const end = piece.to === edge.length ? edge.length - shut : piece.to - edge.cap
      const grown = clamp((end - start) / 8, 0, 1)
      if (grown === 0) continue
      const [radius, corner] = [edge.width, edge.cap].map((r) => born(r, grown))
      const flat = [piece.from > 0 || (edge.kind === 'front' && closed === 0), piece.to < edge.length || (edge.kind === 'front' && shut === 0)]
      const core = [piece.from === 0 ? start : Math.min(end, start + rounding), piece.to === edge.length ? end : Math.max(start, end - rounding)]
      add(along(edge, Math.min(...core)), along(edge, Math.max(...core)), radius, radius, `${edge.name} corridor`)
      for (const [n, tip] of [start, end].entries()) if (flat[n]) add(...SIDES.map((side) => beside(edge, side, tip, rounding)), corner, corner, `${edge.name} shoulder`)
    }
  }
  for (const link of links) if (link.bridge) {
    const { bridge: [from, to], edge: { cap, name } } = link
    const long = Math.hypot(...minus(to, from))
    const short = clamp(2 * cap - TIGHT * link.slack, 0, long)
    if (short < long) add(from, from.map((v, n) => mix(to[n], v, short / (long || 1))), cap, cap, `${name} bridge`)
  }

  for (const front of fronts) {
    for (const knot of front.knots) {
      knot.grown = smoothstep(0, front.pitch, knot.to - knot.from)
      knot.marks = [knot.from - front.cap, knot.to + front.cap]
      const middle = !knot.before ? knot.from : !knot.after ? knot.to : (knot.from + knot.to) / 2
      const gap = knot.through ? Math.min(2 * s.wall, gapOf(knot.through)) : 2 * s.wall
      for (const [way, piece, wall] of [[-1, knot.before, knot.from], [1, knot.after, knot.to]]) if (piece) for (const side of SIDES) {
        const radius = born(Math.min(front.cap, 0.3 * front.width), knot.grown)
        const far = Math.min(Math.abs(wall - middle) + front.cap, 2.4 * front.pitch)
        const near = Math.min(far, Math.abs(wall - middle) + front.cap - (gap / 2 + front.cap))
        add(...[0, near].map((t) => beside(front, side, wall + way * front.cap - way * t, 0.45 * front.width)), radius, radius, `${front.name} rung`)
      }
    }
    for (const flank of front.sides) for (const { lids, from, to } of front.knots) {
      const lid = lids.get(flank.side)
      if (lid.weight === 0) continue
      const [inner, outer] = bendAt(front, (from + to) / 2, flank)
      const shift = front.beam * (outer - inner)
      const room = (x) => -outside(...beside(front, flank.side, x, lidded(front))) - s.lid - s.wall
      const kept = (stop, end) => (room(end) >= 0 ? end : mix(stop, end, clamp(room(stop) / (room(stop) - room(end)), 0, 1)))
      const [low, high] = [Math.min(...lid.stops), Math.max(...lid.stops)]
      lid.span = [kept(low, Math.min(from + front.cap / 2 + shift, low)), kept(high, Math.max(to - front.cap / 2 + shift, high))]
    }
  }
  for (const { lids, ...link } of links) if (lids) {
    const [lid, next] = lids
    const middle = (lid.span[1] + next.span[0]) / 2
    const reach = Math.max(-8, -TIGHT * link.slack) / 2 + s.lid
    lid.span[1] = Math.max(lid.span[1], middle - reach)
    next.span[0] = Math.min(next.span[0], middle + reach)
  }
  for (const front of fronts) for (const { lids } of front.knots) for (const { side, weight, span } of lids.values()) {
    if (weight > 0) add(...span.map((x) => beside(front, side, x, lidded(front))), born(s.lid, weight), born(s.lid, weight), `${front.name} lid`)
  }
  return { lidded, tipGap: (link) => (link ? Math.min(s.wall, gapOf(link)) : s.wall) }
}
