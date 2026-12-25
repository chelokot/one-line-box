import { clamp, mix, mixPoint, smoothstep, distance } from './vector.js'
import { SHARED, SAMPLES, createView, findEdge, signOn } from './geometry.js'
import { createWeaver } from './weave.js'

const TIP = { kind: 'tip' }
const dot = (a, b) => a[0] * b[0] + a[1] * b[1]

export const defaults = {
  canvas: 1080,
  halfSize: [0.62, 0.95, 1.3],
  bar: 0.095,
  ridgeSoftness: 0.26,
  camera: 8,
  focal: 2250,
  pitch: 0.082,
  radius: 4.1,
  channel: 5.2,
  slack: 3,
  steepness: 5,
  minimumSpacing: 13.5,
  minimumRadius: 2.6,
  duty: 0.24,
  axis: 1,
  gateSide: { '0,1': 1, '0,-1': -1, '2,1': -1, '2,-1': 1 },
}

export const draw = (orientation, p) => {
  const view = createView(orientation, p)
  return { ...compose(view, p), view }
}
const compose = (view, p) => {
  const { bars, facing, visible, height, half, plane, eye } = view
  const weaver = createWeaver(view, p)
  const { tip, reachTip } = weaver
  const spin = p.axis
  const barAt = (axis, otherAxis, otherSign, thirdSign) => bars[findEdge(axis, otherAxis, otherSign, thirdSign)]
  const towards = (bar, normal) => bar.sideOf(dot(normal, bar.normal) > 0 ? 1 : -1)
  const pole = (side) => (side === 0 ? 1 : -1)
  const reachOf = (axis) => (eye[axis] - plane(axis, -facing[axis])) / (plane(axis, facing[axis]) - plane(axis, -facing[axis]))
  const others = [0, 1, 2].filter((axis) => axis !== spin)
  const front = reachOf(others[0]) > reachOf(others[1]) ? others[0] : others[1]
  const side = others.find((axis) => axis !== front)
  const gateSign = p.gateSide[`${front},${facing[front]}`]
  const lean = clamp(eye[spin] / half[spin], -1, 1)
  const inside = (bar, x, margin = 0.15) => clamp(x, mix(bar.low, bar.high, margin), mix(bar.low, bar.high, 1 - margin))
  const gap = (bar, x) => {
    const scale = distance(bar.truth(x - 0.01), bar.truth(x + 0.01)) / 0.02
    return Math.max(bar.spacing(x), (2 * p.radius + p.channel + 2) / scale) / 2
  }
  const openGate = (bar, x) => { const h = gap(bar, x); bar.cuts.push({ by: 'gate', from: x - h, to: x + h, before: TIP, after: TIP }) }

  const farMeeting = (bar, hiddenAxis) => {
    const shownAxis = 3 - hiddenAxis - bar.edge.axis
    const at = (end) => {
      const post = barAt(hiddenAxis, shownAxis, -signOn(bar.edge, shownAxis), end)
      return bar.meet(post.start, post.direction)
    }
    const weight = (clamp(eye[bar.edge.axis] / half[bar.edge.axis], -1, 1) + 1) / 2
    return mix(at(1), at(-1), weight)
  }
  for (const bar of bars) {
    if (bar.rank !== 1) continue
    const hiddenAxis = visible(bar.edge.b, bar.edge.signB) ? bar.edge.k : bar.edge.b
    const shownAxis = 3 - hiddenAxis - bar.edge.axis
    const weigh = (axis) => 1 / (Math.abs(height(axis, signOn(bar.edge, axis))) + 0.05) ** 2
    const appearing = weigh(hiddenAxis)
    const vanishing = weigh(shownAxis)
    const middle = (bar.low + bar.high) / 2
    const lean = clamp(eye[bar.edge.axis] / half[bar.edge.axis], -1, 1)
    const outward = mix(middle, lean > 0 ? bar.low : bar.high, 0.5 * Math.abs(lean))
    bar.gate = (appearing * inside(bar, farMeeting(bar, hiddenAxis)) + vanishing * outward) / (appearing + vanishing)
  }
  const pair = [1, -1].map((sign) => barAt(spin, side, gateSign, sign))
  const inner = pair.find((bar) => bar.rank !== 1)
  const outer = pair.find((bar) => bar !== inner)
  const walls = [-1, 1].map((sign) => {
    const wall = [1, -1].map((s) => barAt(side, spin, sign, s)).find((bar) => bar.rank !== 1) ?? barAt(side, spin, sign, -facing[front])
    return clamp(inner.meet(wall.start, wall.direction), inner.low, inner.high)
  })
  const beside = (bar, x) => x + lean * gap(bar, x)
  if (inner.rank === 2) inner.gate = beside(inner, mix(walls[1], walls[0], (lean + 1) / 2))
  else inner.gate = (walls[0] + walls[1]) / 2
  const wallness = 1 - smoothstep(0.25, 0.9, Math.abs(height(side, gateSign)))
  if (outer.rank === 1 && inner.rank === 0) outer.gate = mix(outer.gate, beside(outer, outer.gate), wallness)

  const crossing = (under, over, sign) => {
    const steps = SAMPLES
    const xs = Array.from({ length: steps + 1 }, (_, i) => mix(under.low, under.high, i / steps))
    const points = xs.map((x) => over.coordinates(under.point(x)))
    const beyond = points.map(([along, across]) => Math.abs(across) - over.width(across, along / over.length) - p.radius - p.channel - p.slack)
    const root = (values, i) => mix(xs[i], xs[i + 1], values[i] / (values[i] - values[i + 1]))
    const heights = points.map(([, across]) => across)
    const near = (i) => points[i][0] > -40 && points[i][0] < over.length + 40
    let ridge = null
    for (let i = 0; i < steps; i++) if (heights[i] * heights[i + 1] < 0 && near(i)) ridge = { x: root(heights, i), i }
    if (!ridge) return null
    let from = under.low - 1
    let to = under.high + 1
    for (let i = ridge.i; i >= 0; i--) if (beyond[i] >= 0 && beyond[i + 1] < 0) { from = root(beyond, i); break }
    for (let i = ridge.i; i < steps; i++) if (beyond[i] < 0 && beyond[i + 1] >= 0) { to = root(beyond, i); break }
    const at = over.inverse(over.coordinates(under.point(ridge.x))[0])
    return { from, to, at: clamp(at, over.low, over.high), before: heights[ridge.i] > 0 ? 1 : -1, x: ridge.x }
  }
  const link = (target) => ({ kind: 'link', target })
  const approach = (over, x, sideIndex, amount = 1) => {
    const end = tip(over, x, sideIndex)
    const [along, across] = over.coordinates(end)
    const sign = over.sideOf(1) === sideIndex ? 1 : -1
    const rise = Math.max(0, over.width(sign, along / over.length) + p.radius + p.channel + p.slack - across * sign) * sign * amount
    return [end, [end[0] + over.normal[0] * rise, end[1] + over.normal[1] * rise]]
  }
  const handled = new Set()
  const pairKey = (a, b) => `${a.index}|${b.index}`
  const extra = []

  const emergence = (exposure) => 0.24 * smoothstep(-14, 0, exposure) + 0.76 * smoothstep(0, 45, exposure)

  const applyLens = (axis, sign) => {
    const members = bars.filter((bar) => bar.edge.axis !== axis && signOn(bar.edge, axis) === sign)
    const neighbour = (bar) => (bar.edge.b === axis ? [bar.edge.k, bar.edge.signK] : [bar.edge.b, bar.edge.signB])
    const over = members.filter((bar) => visible(...neighbour(bar)))
    const under = members.filter((bar) => !visible(...neighbour(bar)))
    if (!over.length || !under.length) return
    const ends = over.flatMap((bar) => bar.ends)
    const terminals = ends.filter((vertex) => ends.filter((candidate) => candidate === vertex).length === 1)
    const chain = (list) => {
      const rest = [...list]
      const path = []
      let vertex = terminals[0]
      while (rest.length) {
        const i = rest.findIndex((bar) => bar.ends.includes(vertex))
        const [bar] = rest.splice(i, 1)
        const forward = bar.ends[0] === vertex
        vertex = bar.ends[forward ? 1 : 0]
        path.push({ bar, first: forward ? bar.low : bar.high, last: forward ? bar.high : bar.low, vertex })
      }
      return path
    }
    if (under.includes(inner) && !outer.ends.includes(terminals[0])) terminals.reverse()
    const top = chain(over)
    const bottom = chain(under)
    const origin = top[0].bar.truth(top[0].first)
    const target = top.at(-1).bar.truth(top.at(-1).last)
    const length = distance(origin, target)
    const u = [(target[0] - origin[0]) / length, (target[1] - origin[1]) / length]
    const posts = bottom.slice(0, -1).map(({ vertex }) => bars.find((bar) => bar.edge.axis === axis && bar.ends.includes(vertex)))
    const postEnd = (post) => (sign > 0 ? post.high : post.low)
    const postVector = posts[0].truth(-postEnd(posts[0])).map((value, i) => value - posts[0].truth(postEnd(posts[0]))[i])
    const before = height(axis, sign) > 0
    let n = [-u[1], u[0]]
    if (dot(n, postVector) > 0 === before) n = [-n[0], -n[1]]
    const local = (point) => { const d = [point[0] - origin[0], point[1] - origin[1]]; return [dot(d, u), dot(d, n)] }
    const joints = top.map(({ bar, first, last }) => ({ bar, first, last, a: local(bar.truth(first)), b: local(bar.truth(last)) }))
    const topAt = (s) => joints.find(({ b }) => s <= b[0]) ?? joints.at(-1)
    const baseHeight = (s) => { const { a, b } = topAt(s); return mix(a[1], b[1], (s - a[0]) / (b[0] - a[0])) }
    const topWidth = (s) => {
      const { bar, a, b, first } = topAt(s)
      const t = clamp((s - a[0]) / (b[0] - a[0]), 0, 1)
      return bar.width(dot(n, bar.normal) > 0 ? 1 : -1, first === bar.low ? t : 1 - t)
    }
    const separation = Math.max(...posts.map((post) => { const [s, h] = local(post.truth(postEnd(post))); return Math.abs(h - baseHeight(s)) }))
    const middle = topAt(length / 2).bar
    const open = (2 * separation) / (middle.width(1, 0.5) + middle.width(-1, 0.5))
    const strength = 1 - smoothstep(2.4, 4.5, open)
    if (strength === 0) return
    const level = (s) => topWidth(s) - p.radius
    const full = (s) => topWidth(s) + p.radius + p.channel + p.slack
    const exposure = Math.max(...posts.map((post) => { const [s, h] = local(post.truth(postEnd(post))); return Math.abs(h - baseHeight(s)) - level(s) }))
    const z = before ? smoothstep(0, 45, exposure) : emergence(exposure)
    const displace = (offset) => {
      for (const { bar } of bottom) {
        bar.push ??= Array.from({ length: SAMPLES + 1 }, () => [0, 0])
        for (let j = 0; j <= SAMPLES; j++) {
          const [s, h] = local(bar.truth(mix(bar.low, bar.high, j / SAMPLES)))
          const actual = h - baseHeight(s)
          const shift = (Math.max(actual, offset(s)) - actual) * strength
          bar.push[j] = [n[0] * shift, n[1] * shift]
        }
      }
    }
    for (const { bar } of bottom) for (const { bar: upper } of top) {
      bar.dominated.set(upper.index, { role: 'under', strength })
      upper.dominated.set(bar.index, { role: 'over', strength })
      handled.add(pairKey(bar, upper))
    }
    if (before) {
      const lift = smoothstep(0, 0.2, z)
      const offset = (s) => Math.min(mix(level(s), full(s), lift), 1.2 * Math.max(0, s), 1.2 * Math.max(0, length - s))
      displace(offset)
      const spread = smoothstep(0.12, 1, z)
      for (const { bar } of bottom) {
        if (bar.gate === undefined || bar.gateDone) continue
        const h = gap(bar, bar.gate)
        bar.cuts.push({ by: 'before', from: mix(bar.low - 0.2, bar.gate - h, spread), to: mix(bar.high + 0.2, bar.gate + h, spread), before: TIP, after: TIP })
        bar.gateDone = true
      }
      return
    }

    const quad = bottom.some(({ bar }) => bar === inner)
    const closed = z < 0.24
    const slide = smoothstep(0.24, 1, z)
    const toPost = smoothstep(0.85, 1, slide)
    const along = clamp(slide / 0.85, 0, 1)
    const corner = top.length === 2 ? bars.find((bar) => bar.edge.axis === axis && bar.ends.includes(top[0].vertex)) : null
    const cornerSpot = corner && (() => {
      const x = postEnd(corner)
      const [s] = local(corner.truth(x))
      const point = corner.truth(x)
      const offset = Math.max(full(s))
      const spot = corner.meet([point[0] + n[0] * offset, point[1] + n[1] * offset], u)
      return { x, s, spot }
    })()
    const aligned = (bar, post, x) => {
      const nearSide = towards(bar, n)
      const [wanted] = local(post.truth(postEnd(post)))
      let spot = x
      for (let i = 0; i < 4; i++) {
        const scale = local(bar.truth(spot + 0.01))[0] - local(bar.truth(spot))[0]
        spot = clamp(spot + ((wanted - local(reachTip(bar, spot, nearSide))[0]) * 0.01) / scale, bar.low, bar.high)
      }
      return mix(x, spot, strength * smoothstep(-20, -4, exposure))
    }
    const bubbles = joints.map(({ bar, first, last }, j) => {
      const nearSide = towards(bar, n)
      const forward = last > first ? 1 : -1
      const post = posts.find((candidate) => {
        const x = bar.meet(candidate.start, candidate.direction)
        return x > bar.low && x < bar.high
      })
      const home = post && aligned(bar, post, clamp(bar.meet(post.start, post.direction), bar.low, bar.high))
      if (post && bar !== outer) bar.gate = mix(bar.gate, home, strength)
      if (post && bar === outer && !quad) bar.gate = mix(bar.gate, home, strength)
      const h = gap(bar, bar.gate)
      const seeded = quad && post && !!bars.length && j === joints.findIndex((joint) => joint.bar === outer)
      const early = seeded ? home : bar.gate - forward * h
      const late = seeded ? null : bar.gate + forward * h
      return { bar, first, last, forward, nearSide, post, h, seeded, home, early, late, j }
    })
    const heightOf = (bar, x, sideIndex) => { const [s, height] = local(tip(bar, x, sideIndex)); return [s, height - baseHeight(s)] }
    const ports = []
    for (const bubble of bubbles) {
      const { bar, first, last, nearSide, post, h, seeded, early, late, j } = bubble
      const sign0 = pole(nearSide)
      const poke = { low: sign0 > 0 ? 0 : -1, high: sign0 > 0 ? 1 : 0 }
      if (post) {
        const at = home
        if (seeded) { if (slide === 0) bar.threads.push({ x: at, weight: 1, low: -1, high: 1 }) }
        else if (closed) {
          const shrink = 1 - smoothstep(0, 0.12, z)
          bar.threads.push({ x: at, weight: 1, low: sign0 > 0 ? -shrink : -1, high: sign0 > 0 ? 1 : shrink })
        }
      }
      if (!seeded) {
        const rise = smoothstep(0, 0.12, z)
        const relax = smoothstep(0.12, 0.24, z)
        if (closed) {
          bar.gateDone = true
          bar.flats.push({ from: bar.gate - 2.2 * h, to: bar.gate + 2.2 * h, side: nearSide, weight: rise * (1 - relax) })
          bar.flats.push({ from: bar.gate - h, to: bar.gate + h, side: nearSide, weight: rise })
          for (const x of [bar.gate - h, bar.gate + h]) bar.threads.push({ x, weight: relax, ...poke })
        }
      }
      if (seeded || !closed) {
        const startTarget = j === 0 ? first : first
        const left = mix(early, startTarget, j === 0 ? slide : along)
        const right = seeded ? null : mix(late, last, j === joints.length - 1 ? slide : along)
        if (!seeded || slide > 0) bar.threads.push({ x: left, weight: 1, ...poke })
        if (right !== null) bar.threads.push({ x: right, weight: 1, ...poke })
        ports.push({ bubble, left, right })
      }
    }
    const spans = ports.map(({ bubble, left, right }) => {
      const { bar, nearSide, seeded, post, j } = bubble
      const leftPort = heightOf(bar, left, nearSide)
      const rightPort = seeded ? null : heightOf(bar, right, nearSide)
      return { bubble, leftPort, rightPort, leftAt: left, rightAt: right }
    })
    const growth = 1.2 * smoothstep(0, 0.12, slide)
    const offset = (s) => {
      let value = full(s)
      if (closed) return level(s)
      for (const { bubble, leftPort, rightPort } of spans) {
        const isFirst = bubble.j === 0
        const isLast = bubble.j === joints.length - 1
        if (leftPort && (isFirst || s >= leftPort[0] - 1)) {
          const floor = isFirst ? leftPort[1] : mix(leftPort[1], full(s), toPost)
          value = Math.min(value, floor + growth * Math.max(0, s - leftPort[0]))
        }
        if (rightPort && (isLast || s <= rightPort[0] + 1)) {
          const floor = isLast ? rightPort[1] : mix(rightPort[1], full(s), toPost)
          if (isLast || bubble.j === 0) value = Math.min(value, floor + growth * Math.max(0, rightPort[0] - s))
        }
      }
      return Math.max(0, value)
    }
    displace(offset)
    const xOf = ({ bar }, s) => bar.inverse(bar.coordinates(bar.truth(bar.low))[0] + dotAlong(bar, s))
    const dotAlong = (bar, s) => {
      const a = local(bar.start)[0]
      const b = local(bar.end)[0]
      return ((s - a) / (b - a)) * bar.length
    }
    const hide = (from, to, before0, after0) => {
      for (const { bar } of bottom) {
        const ends = [local(bar.start)[0], local(bar.end)[0]]
        const flip = ends[0] > ends[1]
        const [near, far] = flip ? [ends[1], ends[0]] : ends
        if (to <= near || from >= far) continue
        const a = from <= near ? (flip ? bar.high + 1 : bar.low - 1) : xOf({ bar }, from)
        const b = to >= far ? (flip ? bar.low - 1 : bar.high + 1) : xOf({ bar }, to)
        bar.cuts.push(flip ? { by: 'hide', from: b, to: a, before: after0, after: before0 } : { by: 'hide', from: a, to: b, before: before0, after: after0 })
      }
    }
    if (closed && !quad) hide(-1e4, 1e4, TIP, TIP)
    else {
      let hiddenFrom = -1e4
      let before0 = TIP
      const cross = corner && (() => {
        const found = bottom.map(({ bar }) => ({ bar, hit: crossing(bar, corner) })).find(({ hit }) => hit)
        if (found) {
          cornerSpot.spot = found.hit.at
          const at = (x) => local(found.bar.truth(clamp(x, found.bar.low, found.bar.high)))[0]
          const range = [at(found.hit.from), at(found.hit.to)]
          return { left: Math.min(...range), right: Math.max(...range) }
        }
        const base = cornerSpot
        const widthLow = corner.width(dot(u, corner.normal) > 0 ? -1 : 1, 0.5) + p.radius + p.channel + p.slack
        const widthHigh = corner.width(dot(u, corner.normal) > 0 ? 1 : -1, 0.5) + p.radius + p.channel + p.slack
        return { left: base.s - widthLow, right: base.s + widthHigh }
      })()
      const leftSide = corner && towards(corner, [-u[0], -u[1]])
      const cornerX = corner && mix(cornerSpot.x, cornerSpot.spot, toPost)
      const toCorner = (sideIndex) => link(() => approach(corner, cornerX, sideIndex, toPost))
      for (const { bubble, leftPort, rightPort, leftAt, rightAt } of spans) {
        const isFirst = bubble.j === 0
        const isLast = bubble.j === joints.length - 1
        const viaBar = (x) => link(() => [tip(bubble.bar, x, bubble.nearSide)])
        const start = isFirst ? leftPort[0] : Math.max(leftPort[0], cross.right)
        const startLink = isFirst || toPost === 0 ? viaBar(leftAt) : toCorner(1 - leftSide)
        if (start > hiddenFrom && !(isFirst && slide === 1)) hide(hiddenFrom, start, before0, startLink)
        if (bubble.seeded) {
          const forwardBar = inner
          const h = gap(inner, inner.gate)
          const postX = bubble.post && inner.ends.indexOf(bottom.find(({ bar }) => bar !== inner)?.vertex) === 0 ? inner.low : inner.high
          const gateS = local(inner.truth(inner.gate))[0]
          const farS = cross ? cross.left : length
          const nearEdge = mix(postX, inner.gate + Math.sign(postX - inner.gate) * h, slide)
          const farX = cross ? xOf({ bar: inner }, farS) : (postX === inner.low ? inner.high : inner.low)
          const farEdge = mix(farX, inner.gate - Math.sign(postX - inner.gate) * h, smoothstep(0.85, 1, slide))
          inner.gateDone = true
          inner.cuts.push(postX === inner.low
            ? { from: nearEdge, to: farEdge, before: TIP, after: TIP }
            : { from: farEdge, to: nearEdge, before: TIP, after: TIP })
          if (cross) { hiddenFrom = cross.left; before0 = toPost > 0 ? toCorner(leftSide) : TIP } else hiddenFrom = Infinity
        } else {
          const finish = isLast ? rightPort[0] : Math.min(rightPort[0], cross.left)
          hiddenFrom = finish
          before0 = isLast || toPost === 0 ? viaBar(rightAt) : toCorner(leftSide)
          if (isLast && slide === 1) hiddenFrom = Infinity
        }
      }
      if (hiddenFrom < Infinity) hide(hiddenFrom, 1e4, before0, TIP)
      if (corner) {
        if (toPost > 0) corner.threads.push({ x: cornerX, weight: 1, low: -1, high: 1 })
        for (const { bar } of bottom) handled.add(pairKey(bar, corner))
      }
    }
    posts.forEach((post) => {
      const end = postEnd(post)
      const vertexBar = bottom.find(({ bar }) => bar.ends.includes(post.ends[sign > 0 ? 1 : 0]))
      const at = () => vertexBar.bar.point(vertexBar.bar.ends[0] === post.ends[sign > 0 ? 1 : 0] ? vertexBar.bar.low : vertexBar.bar.high)
      let x = end
      const inward = end > 0 ? -1 : 1
      for (let i = 0; i < 200; i++) {
        const [s, h] = local(post.truth(x))
        if (h - baseHeight(s) >= full(s)) break
        x += inward * 0.01
      }
      const bubble = bubbles.find((candidate) => candidate.post === post)
      const { bar, nearSide, seeded, home } = bubble ?? bubbles[0]
      const target = closed && !(seeded && slide > 0) && bubble
        ? link(() => approach(bar, home, nearSide))
        : link(() => [at()])
      if (x === end && closed && !(seeded && slide > 0) && bubble) {
        post.cuts.push(end > 0 ? { from: end - 1e-6, to: end + 1, before: target, after: TIP } : { from: end - 1, to: end + 1e-6, before: TIP, after: target })
      } else if (x !== end) {
        const exact = refine(post, x, inward, (point) => { const [s, h] = local(point); return h - baseHeight(s) - full(s) })
        post.cuts.push(end > 0 ? { from: exact, to: end + 1, before: target, after: TIP } : { from: end - 1, to: exact, before: TIP, after: target })
      }
      for (const { bar: upper } of top) handled.add(pairKey(post, upper))
    })
  }
  const refine = (bar, x, inward, value) => {
    let a = x - inward * 0.01
    let b = x
    for (let i = 0; i < 24; i++) { const m = (a + b) / 2; if (value(bar.truth(m)) >= 0) b = m; else a = m }
    return b
  }

  const applyOverlap = () => {
    const other = [front, side]
    const top = barAt(spin, front, facing[front], facing[side])
    const bottom = barAt(spin, front, -facing[front], -facing[side])
    if (top.rank !== 2 || Math.abs(eye[spin]) < half[spin]) return
    const up = facing[spin]
    const near = up > 0 ? top.high : top.low
    const far = up > 0 ? bottom.low : bottom.high
    const [, height0] = top.coordinates(bottom.truth(far))
    const [farAlong] = top.coordinates(bottom.truth(far))
    const nearAlong = top.coordinates(top.truth(near))[0]
    if (farAlong < 0 || farAlong > top.length) return
    const direction = height0 > 0 ? 1 : -1
    const n = [top.normal[0] * direction, top.normal[1] * direction]
    const width = (along) => top.width(direction, along / top.length)
    const open = (2 * Math.abs(height0)) / (top.width(1, 0.5) + top.width(-1, 0.5))
    const strength = 1 - smoothstep(2.4, 4.5, open)
    if (strength === 0) return
    const exposure = Math.abs(height0) - width(farAlong) + p.radius
    const nearSide = top.sideOf(direction)
    const sign0 = pole(nearSide)
    const poke = { low: sign0 > 0 ? 0 : -1, high: sign0 > 0 ? 1 : 0 }
    const bubble = inner === top
    const z = bubble ? emergence(exposure) : smoothstep(0, 45, exposure)
    const spins = Math.sign(nearAlong - farAlong)
    const arms = [front, side].map((axis) => bars.find((bar) => bar.edge.axis === axis && bar.ends.includes(bottom.ends[up > 0 ? 0 : 1])))
    const crossingArm = arms.find((arm) => {
      const end = arm.ends[0] === bottom.ends[up > 0 ? 0 : 1] ? arm.end : arm.start
      return top.coordinates(end)[1] * direction < 0
    })
    const anchor = clamp(top.meet(crossingArm.start, crossingArm.direction), top.low, top.high)
    const closed = bubble && z < 0.24
    const slide = bubble ? smoothstep(0.24, 1, z) : 1
    const lift = bubble ? smoothstep(0, 0.2, slide) : smoothstep(0, 0.12, z)
    const level = (along) => width(along) - p.radius
    const full = (along) => width(along) + p.radius + p.channel + p.slack
    const rail = bars.find((bar) => bar.edge.axis !== spin && bar.ends.includes(top.ends[up > 0 ? 1 : 0]) && (() => {
      const away = bar.ends[0] === top.ends[up > 0 ? 1 : 0] ? bar.end : bar.start
      return top.coordinates(away)[1] * direction > 0
    })())
    const railStart = rail.ends[0] === top.ends[up > 0 ? 1 : 0] ? rail.low : rail.high
    const inwardX = Math.sign((up > 0 ? top.low : top.high) - near)
    const seed = anchor - inwardX * 2 * gap(top, anchor)
    const reach = mix(seed, near, clamp(slide / 0.85, 0, 1))
    const port = bubble && !closed ? top.coordinates(tip(top, reach, nearSide)) : null
    const toRail = smoothstep(0.85, 1, slide)
    top.threads.push({ x: anchor, weight: 1, low: -1, high: 1 })
    const [homeAlong] = top.coordinates(tip(top, anchor, nearSide))
    bottom.push = Array.from({ length: SAMPLES + 1 }, (_, j) => {
      const [along, across] = top.coordinates(bottom.truth(mix(bottom.low, bottom.high, j / SAMPLES)))
      const inside = clamp(along, Math.min(farAlong, nearAlong), Math.max(farAlong, nearAlong))
      const actual = across * direction
      let wanted = mix(level(inside), full(inside), lift)
      if (port) {
        const floor = mix(port[1] * direction, full(inside), toRail)
        wanted = Math.min(wanted, floor + 1.2 * smoothstep(0, 0.12, slide) * Math.max(0, (port[0] - inside) * spins))
      }
      const beyond = Math.abs(along - inside)
      const fade = beyond === 0 ? 1 : (1 - smoothstep(0, 90, beyond)) * smoothstep(0, 0.5, z)
      const shift = (Math.max(actual, wanted) - actual) * strength * fade
      const slip = (homeAlong - farAlong) * (1 - lift) * (1 - smoothstep(0, 60, Math.abs(along - farAlong)))
      return [n[0] * shift + top.direction[0] * slip, n[1] * shift + top.direction[1] * slip]
    })
    const vertex = () => bottom.point(far)
    const raised = () => {
      const point = vertex()
      const [along, across] = top.coordinates(point)
      const rise = Math.max(0, full(along) - across * direction)
      return [point, [point[0] + n[0] * rise, point[1] + n[1] * rise]]
    }
    const crossBar = crossing(bottom, rail)
    const railSide = rail.sideOf(rail.coordinates(bottom.truth(up > 0 ? bottom.high : bottom.low))[1] > 0 ? 1 : -1)
    const nearX = bottom.meet(top.truth(near), n)
    const railX = crossBar ? crossBar.at : railStart
    const outward = link(() => approach(rail, railX, railSide))
    const inwardLink = link(() => approach(rail, mix(railStart, railX, bubble ? toRail : 1), 1 - railSide, bubble ? toRail : 1))
    rail.threads.push({ x: railX, weight: 1, low: -1, high: 1 })
    handled.add(pairKey(bottom, rail))
    const orient = (inner0, outer0, before0, after0) => bottom.cuts.push(up > 0 ? { by: 'overlap', from: inner0, to: outer0, before: before0, after: after0 } : { from: outer0, to: inner0, before: after0, after: before0 })
    const hiddenIn = crossBar ? (up > 0 ? crossBar.from : crossBar.to) : nearX
    const hiddenOut = crossBar ? (up > 0 ? crossBar.to : crossBar.from) : nearX + up * 0.02
    const nearest = (a, b) => (up > 0 ? Math.min(a, b) : Math.max(a, b))
    if (bubble) {
      top.gateDone = true
      if (closed) {
        const rise = smoothstep(0, 0.12, z)
        const relax = smoothstep(0.12, 0.24, z)
        const span = [anchor, seed]
        const widest = [anchor, anchor + 1.6 * (seed - anchor)]
        top.flats.push({ from: Math.min(...widest), to: Math.max(...widest), side: nearSide, weight: rise * (1 - relax) })
        top.flats.push({ from: Math.min(...span), to: Math.max(...span), side: nearSide, weight: rise })
        top.threads.push({ x: seed, weight: relax, ...poke })
        orient(far - up, hiddenOut, TIP, outward)
      } else {
        const range = [anchor, seed]
        top.cuts.push({ from: Math.min(...range), to: Math.max(...range), before: TIP, after: TIP })
        top.threads.push({ x: reach, weight: 1, ...poke })
        const portX = bottom.meet(tip(top, reach, nearSide), n)
        orient(nearest(portX, hiddenIn), hiddenOut, toRail > 0 ? inwardLink : link(() => [tip(top, reach, nearSide)]), outward)
      }
    } else {
      orient(hiddenIn, hiddenOut, inwardLink, outward)
      if (bottom === inner) {
        const spread = smoothstep(0.12, 1, z)
        const h = gap(bottom, bottom.gate)
        orient(mix(far - up * 0.2, bottom.gate - up * h, spread), mix(hiddenIn + up * 0.05, bottom.gate + up * h, spread), TIP, TIP)
        bottom.gateDone = true
      }
    }
    for (const arm of arms) {
      handled.add(pairKey(arm, top))
      const end = arm.ends[0] === bottom.ends[up > 0 ? 0 : 1] ? arm.low : arm.high
      const inward = end === arm.low ? 1 : -1
      const out = arm === crossingArm ? -1 : 1
      const clearanceAt = (point) => { const [along, across] = top.coordinates(point); const offset = across * direction * out; return offset - (out > 0 ? full(along) : top.width(-direction, along / top.length) + p.radius + p.channel + p.slack) }
      let x = end
      for (let i = 0; i < 260 && clearanceAt(arm.truth(x)) < 0; i++) x += inward * 0.01
      const target = arm === crossingArm ? link(() => approach(top, anchor, 1 - nearSide)) : link(raised)
      if (x !== end) {
        const exact = refine(arm, x, inward, clearanceAt)
        arm.cuts.push(inward > 0 ? { from: end - 1, to: exact, before: TIP, after: target } : { from: exact, to: end + 1, before: target, after: TIP })
      }
      if (arm === crossingArm) extra.push(() => [vertex(), tip(top, anchor, nearSide)])
    }
  }

  for (const before of [false, true])
    for (const axis of [0, 1, 2]) for (const sign of [1, -1]) if (height(axis, sign) > 0 === before) applyLens(axis, sign)
  applyOverlap()

  for (const bar of bars) if (bar.gate !== undefined && !bar.gateDone) openGate(bar, bar.gate)

  for (const under of bars) for (const over of bars) {
    if (over.rank <= under.rank || over.edge.axis === under.edge.axis || SHARED[under.index][over.index] || handled.has(pairKey(under, over))) continue
    const found = crossing(under, over)
    if (!found) continue
    const sides = [over.sideOf(found.before), over.sideOf(-found.before)]
    over.threads.push({ x: found.at, weight: 1, low: -1, high: 1 })
    under.cuts.push({ by: 'cross', from: found.from, to: found.to, before: link(() => approach(over, found.at, sides[0])), after: link(() => approach(over, found.at, sides[1])) })
    if (found.from < under.low) extra.push(() => [under.point(under.low), tip(over, found.at, sides[0])])
    if (found.to > under.high) extra.push(() => [under.point(under.high), tip(over, found.at, sides[1])])
  }

  for (const bar of bars) weaver.weave(bar)
  for (const segment of extra) weaver.put(...segment())
  return { strokes: weaver.strokes, front, inner: inner.index, limit: weaver.limit }
}
