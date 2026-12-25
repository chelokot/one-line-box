import { clamp, mix, mixPoint, smoothstep, cross2 } from './vector.js'
import { FAR, along, beside, cornerOf, distanceTo, dot, frameAt, minus, shareOf, spot } from './frame.js'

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
  gap: 5.5,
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
  turn: 20,
  knot: 0.9,
  lid: 2,
  wall: 2.2,
  ease: 6,
}

const UNBORN = -3
const SAMPLES = 120
const LEAD = 3

export const sceneAt = (m, s = style) => {
  const { at, faces, faceAt, edges, fronts, backs, outside } = frameAt(m, s)
  const capsules = []
  const add = (from, to, start, end, name) => capsules.push([...from, ...to, start, end, name])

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
    const margin = ((other?.width ?? 0) + s.gap) / Math.max(b, 0.25)
    const reach = Math.max(...[[0, inner], [1, 0], [2, arm]].map(([beams, shift]) => Math.min(edge.width + beams * edge.beam, 0.5 * l * b) * slope - shift * edge.beam))
    const calm = smoothstep(15, 60, face.thickness)
    const won = other ? dominance(edge, other, face) : 1
    const half = clamp((1 + a) / Math.max(b, 0.1), 0, 2)
    const held = 1 + Math.min(0, won)
    const wins = Math.max(0, won)
    const met = Math.max(0.5 * edge.pitch, (edge.width + edge.beam) * half)
    const marched = mix(0.5 * edge.pitch, clamp(margin + reach, 0.5 * edge.pitch, s.blunt * edge.pitch), calm)
    return { held, wins, calm, inward, slope, turned: [held * calm * (1 - wins), held * calm], bend: [-inward * half, inward * mix(half, arm, wins)], step: held * mix(met, marched, wins) }
  }
  for (const edge of edges) for (const flank of edge.sides) {
    flank.ends = [-edge.heading, edge.heading].map((end) => {
      const near = (1 + look(faceAt(edge.i, end))) / 2
      const shares = flank.beds.length > 1 ? [near, 1 - near] : [1]
      const corners = flank.beds.map((bed, n) => ({ share: shares[n], ...cornerAt(edge, end, flank.side, bed) }))
      const blend = (value) => corners.reduce((sum, corner) => sum + corner.share * value(corner), 0)
      const turned = [0, 1].map((half) => blend((corner) => corner.turned[half]))
      return { corners, held: blend(({ held }) => held), step: blend(({ step }) => step), turned, bend: [0, 1].map((half) => (turned[half] ? blend((corner) => corner.turned[half] * corner.bend[half]) / turned[half] : 0)) }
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
  const opened = ({ beds }) => Math.max(...beds.map(({ open }) => open))

  const crosses = (front, back) => front.i !== back.i
  const knotted = (back) => back.width + s.knot * back.beam
  const lidded = (front) => front.width + 2 * front.beam + s.lid
  const strength = (front, back) => Math.min(front.firm, back.firm)
  const roomOn = {
    front: (front, p) => backs.reduce((room, back) => (crosses(front, back) ? Math.min(room, distanceTo(back, p) - mix(-s.gap, knotted(back), strength(front, back))) : room), FAR),
    back: (back, p) => fronts.reduce((room, front) => Math.min(room, distanceTo(front, p) - lidded(front)), FAR),
  }
  for (const edge of [...fronts, ...backs]) {
    const xs = Array.from({ length: SAMPLES + 1 }, (_, n) => (edge.length * n) / SAMPLES)
    const room = xs.map((x) => roomOn[edge.kind](edge, along(edge, x)))
    const bounds = xs.slice(1).flatMap((x, n) => (room[n] > 0 === room[n + 1] > 0 ? [] : [mix(xs[n], x, room[n] / (room[n] - room[n + 1]))]))
    if (room[0] > 0) bounds.unshift(0)
    if (room.at(-1) > 0) bounds.push(edge.length)
    edge.pieces = Array.from({ length: bounds.length / 2 }, (_, n) => bounds.slice(2 * n, 2 * n + 2))
    const walls = [0, ...edge.pieces.flat(), edge.length]
    edge.knots = Array.from({ length: walls.length / 2 }, (_, n) => ({ from: walls[2 * n], to: walls[2 * n + 1], lids: { 1: { weight: 0, stops: [] }, [-1]: { weight: 0, stops: [] } } })).filter(({ from, to }) => to > from)
  }
  for (const back of backs) for (const piece of back.pieces) for (const y of piece) {
    if (y === 0 || y === back.length) continue
    const p = along(back, y)
    const front = fronts.reduce((best, other) => (distanceTo(other, p) - lidded(other) < distanceTo(best, p) - lidded(best) ? other : best))
    if (!crosses(front, back) || front.knots.length === 0) continue
    const x = shareOf(front, p)
    const away = ({ from, to }) => Math.max(from - x, x - to)
    const knot = front.knots.reduce((best, other) => (away(other) < away(best) ? other : best))
    const lid = knot.lids[Math.sign(dot(minus(p, front.tail), front.normal))]
    lid.weight = Math.max(lid.weight, smoothstep(2, 12, piece[1] - piece[0]) * smoothstep(3 * front.beam, front.beam, away(knot)))
    lid.stops.push(x)
  }

  const narrowest = (edge, end) => Math.min(...edges.filter((other) => other.pieces && cornersOf(other).includes(cornerOf(edge, end))).map(({ width }) => width))
  for (const edge of [...fronts, ...backs]) {
    const heads = [-edge.heading, edge.heading].map((end) => edge.width - narrowest(edge, end))
    const blunt = edge.pitch / 4
    const rounding = Math.max(0, edge.width - blunt)
    for (const [from, to] of edge.pieces) {
      const start = from === 0 ? heads[0] : from + blunt
      const end = to === edge.length ? edge.length - heads[1] : to - blunt
      const born = clamp((end - start) / 8, 0, 1)
      if (born === 0) continue
      const [radius, corner] = [edge.width, blunt].map((r) => mix(UNBORN, r, born))
      const core = [from === 0 ? start : Math.min(end, start + rounding), to === edge.length ? end : Math.max(start, end - rounding)]
      add(along(edge, Math.min(...core)), along(edge, Math.max(...core)), radius, radius, `${edge.name} corridor`)
      for (const [tip, open] of [[start, from === 0], [end, to === edge.length]]) if (!open || edge.kind === 'front') {
        const [p, q] = [1, -1].map((side) => beside(edge, side, tip, rounding))
        add(p, q, corner, corner, `${edge.name} shoulder`)
      }
    }
  }
  for (const front of fronts) for (const { from, to, lids } of front.knots) for (const flank of front.sides) {
    const { weight, stops } = lids[flank.side]
    if (weight === 0) continue
    const [inner, outer] = bendAt(front, (from + to) / 2, flank)
    const shift = front.beam * (outer - inner)
    const radius = mix(UNBORN, s.lid, weight)
    add(...[Math.min(from + shift, ...stops), Math.max(to + shift, ...stops)].map((x) => beside(front, flank.side, x, lidded(front))), radius, radius, `${front.name} lid`)
  }

  const behind = (edge, other, p, side) => Math.max(0, -side * dot(minus(along(other, shareOf(other, p)), edge.tail), edge.normal))
  const clearance = (edge, beds, p, height, side) => {
    if (height < edge.width) return FAR
    let c = 2.5 * (2 - outside(...p) - Math.min(0.9 * height, s.gap - 1))
    const own = Math.max(0, height - edge.width)
    for (const other of edges) {
      if (other === edge || (edge.kind === 'front' && other.kind === 'back')) continue
      if (edge.kind === 'back' && other.kind === 'front') {
        c = Math.min(c, distanceTo(other, p) - lidded(other) - s.gap)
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
        const [ahead, level, back] = [6 * (free + 1.5 - 7 * sharp), 3 * (free + s.gap + 2 - 11 * sharp - own), short].map((room, n) => (n ? Math.max(6 * (free + 1.5 - 5 * sharp - 2 * other.beam), room) : room))
        const within = end === undefined ? 2 * (free * share - (own + 2) * (1 - share)) : won > 0 ? mix(level, ahead, won) : mix(level, back, -won)
        value = mix(value, within, face.open)
      }
      if (value < c) c = Math.min(c, value + 10 * behind(edge, other, p, side))
    }
    return c
  }

  const chevron = (edge, x, flank) => {
    const beam = edge.beam * (1 + 0.5 * s.wander * drift(edge, x, 3 * flank.side))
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
    const radii = spans.map((l, n) => mix(UNBORN, (edge.pitch / 4) * (l ? (knots[n + 1][0] - knots[n][0]) / l : 1), grown))
    const joints = [radii[0], ...radii.slice(1).map((r, n) => (r + radii[n]) / 2), radii.at(-1)]
    let u = 0
    spans.forEach((l, n) => {
      const [a, b] = [from, to].map((t) => clamp((t - u) / (l || 1), 0, 1))
      if (b > a) add(...[a, b].map((t) => point(mixPoint(knots[n], knots[n + 1], t))), mix(joints[n], joints[n + 1], a), mix(joints[n], joints[n + 1], b), `${edge.name} barb`)
      u += l
    })
  }
  const barb = (edge, x, flank, weight) => {
    const shape = chevron(edge, x, flank)
    const { root, base, tip } = shape
    const cap = edge.pitch / 4
    const reach = reachOf(edge, flank, shape)
    if (edge.kind !== 'front') {
      const rooted = edge.kind === 'rim' ? smoothstep(-LEAD, -0.5, outside(...root)) : smoothstep(-0.5 * edge.width, 0.2 * edge.pitch, roomOn.back(edge, root))
      const start = edge.kind === 'rim' ? LEAD : 0
      const left = (reach - start - cap) * weight * rooted
      draw(edge, shape, 0, start + left, weight * clamp(left / 6, 0, 1))
      return
    }
    const room = roomOn.front(edge, root)
    const held = edge.knots.reduce((best, { from, to, lids }) => {
      const away = Math.max(from - x, x - to)
      return away < best.away ? { away, weight: lids[flank.side].weight } : best
    }, { away: FAR, weight: 0 })
    const lidding = held.weight * smoothstep(tip - 6, tip - 1, reach)
    const alive = weight * mix(smoothstep(0, edge.pitch / 2, room), 1, lidding)
    const start = clamp(base + cap - 2 * room, 0, base + cap + s.wall)
    const end = room < 0 ? Math.min(tip - 2 * room, tip + 2 * s.lid) : Math.min(tip, reach) - cap - Math.min(2 * room, s.wall) * lidding * smoothstep(2 * edge.pitch, edge.pitch, room)
    const left = (end - base) * alive
    draw(edge, shape, start, base + left, alive * clamp(left / 6, 0, 1))
  }
  const rung = (back, x, { side }, weight) => {
    for (const front of fronts) {
      if (!crosses(front, back)) continue
      const det = cross2(front.direction, back.direction)
      const steep = smoothstep(0.15, 0.35, Math.abs(det))
      if (steep === 0) continue
      const middle = cross2(minus(back.tail, front.tail), back.direction) / det
      const y = cross2(minus(back.tail, front.tail), front.direction) / det
      if (middle < 0 || middle > front.length || roomOn.front(front, along(front, middle)) > 0) continue
      const across = x - y
      const grown = weight * steep * strength(front, back) * smoothstep(front.width, front.width - 4, Math.abs(across))
      if (grown <= 0) continue
      const way = Math.sign(dot(back.normal, front.direction)) * side
      const reach = knotted(back) / Math.abs(det) + 1
      const start = s.wall / 2 + back.pitch / 4
      const spotAt = (t) => beside(front, 1, middle + way * t, across * Math.sign(det))
      const length = (reach - start) * grown
      const radius = mix(UNBORN, back.pitch / 4, clamp(grown * 2, 0, 1))
      if (length > 0) add(spotAt(reach), spotAt(reach - length), radius, radius, `${back.name} rung`)
    }
  }
  const plug = (edge, x, flank, { share, wins, inward, slope, calm }, end) => {
    const [inner, outer] = bendAt(edge, x, flank)
    const across = (h) => edge.width + h * edge.beam
    const shift = (h) => edge.beam * (h < 1 ? inner * (1 - h) : outer * (h - 1))
    const inside = (h) => inward * (x - end + shift(h)) - across(h) * slope
    const [low, bend] = [0, 1].map((h) => Math.max(0, inside(h)) / edge.beam)
    const top = Math.min(2, s.steepness * low, low > 0 && inside(1) < 0 ? inside(0) / (inside(0) - inside(1)) : 2, 1 + s.steepness * bend, bend > 0 && inside(2) < 0 ? 1 + inside(1) / (inside(1) - inside(2)) : 2)
    const point = (h) => beside(edge, flank.side, x + shift(h), across(h))
    const root = along(edge, x + shift(0))
    const rooted = edge.kind === 'rim' ? 1 : smoothstep(0, 0.5 * edge.pitch, roomOn[edge.kind](edge, root))
    const grown = opened(flank) * share * wins * calm * rooted * clamp(2 * top, 0, 1) * smoothstep(0, edge.pitch / 2, inward * (x - end))
    if (grown === 0) return
    const radius = mix(UNBORN, 1.3 * edge.pitch / 4, grown)
    const line = [root, point(0), point(Math.min(top, 1)), point(top)]
    for (let n = 1; n < line.length; n++) add(line[n - 1], line[n], radius, radius, `${edge.name} plug`)
  }
  const stroke = (edge, x, flank, weight) => {
    const shown = weight * opened(flank) * smoothstep(0, 4, Math.min(x, edge.length - x))
    if (shown <= 0) return
    barb(edge, x, flank, shown)
    if (edge.kind === 'back') rung(edge, x, flank, shown)
  }
  const fill = (edge, flank, held) => {
    const [from, to] = flank.span
    if (to <= from) return
    const slices = 60
    const xAt = (n) => mix(from, to, n / slices)
    const slice = (to - from) / slices
    const bends = Array.from({ length: slices + 1 }, (_, n) => bendAt(edge, xAt(n), flank))
    const passed = [0]
    for (let n = 0; n < slices; n++) {
      const density = [0, 1].map((half) => {
        const [before, after] = [bends[n][half], bends[n + 1][half]]
        return clamp(1 + (s.spread * edge.beam * (after - before)) / slice, 0.4, 2) / Math.hypot(1, (s.lean * (before + after)) / 2)
      })
      passed.push(passed[n] + (slice * (density[0] + density[1])) / (2 * edge.pitch))
    }
    const whole = passed[slices]
    const count = Math.floor(whole)
    const born = smoothstep(0.2, 0.8, whole - count)
    const settled = Math.max(0, count - s.ease)
    const space = (whole - settled) / (count - settled + born)
    for (let n = 1; n <= count; n++) {
      const reached = Math.min(whole, n <= settled ? n : settled + (n - settled) * space)
      const sought = edge.heading > 0 ? reached : whole - reached
      const q = clamp(passed.findIndex((p) => p >= sought - 1e-9), 1, slices)
      stroke(edge, xAt(q - 1 + (sought - passed[q - 1]) / (passed[q] - passed[q - 1])), flank, n < count ? 1 : mix(born, 1, held))
    }
  }
  for (const edge of edges) for (const flank of edge.sides) {
    const { span: [first, last], ends: [near, far] } = flank
    stroke(edge, first, flank, near.held)
    stroke(edge, last, flank, far.held)
    for (const corner of near.corners) for (let x = first - edge.pitch; x > 0; x -= edge.pitch / 2) plug(edge, x, flank, corner, 0)
    for (const corner of far.corners) for (let x = last + edge.pitch; x < edge.length; x += edge.pitch / 2) plug(edge, x, flank, corner, edge.length)
    fill(edge, flank, (edge.heading > 0 ? far : near).held)
  }
  return { outside, capsules, passages: [], edges, thickness: faces.map(({ thickness, seen }) => (seen ? thickness : -thickness)) }
}
