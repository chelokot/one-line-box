import { clamp, mix, mixPoint, smoothstep, distance, segmentDistance, cross2 } from './vector.js'

const add = (p, q, scale = 1) => [p[0] + q[0] * scale, p[1] + q[1] * scale]

export const style = {
  gap: 5,
  margin: 4,
  fanCosine: -0.08,
  fanReach: 20,
  halo: 3.4,
  steepness: 6,
  reach: 1.2,
  squeeze: 0.8,
  brink: 1.2,
  turnFull: 6,
  turnReach: 15,
  crowd: 0.8,
  ripple: 9,
  rippleHeight: 3,
  smoothing: 1.05,
  wobble: 0.1,
}

const noise = (seed) => {
  const x = Math.sin(seed * 127.1 + 311.7) * 43758.5453
  return (x - Math.floor(x)) * 2 - 1
}

export const buildThread = (beams, s = style) => {
  const count = beams.length
  for (const [index, beam] of beams.entries()) {
    beam.index = index
    beam.length = distance(beam.from, beam.to)
    beam.direction = [(beam.to[0] - beam.from[0]) / beam.length, (beam.to[1] - beam.from[1]) / beam.length]
    beam.at = (x) => add(beam.from, beam.direction, x)
    const side = (arm) => Math.sign(cross2(beam.direction, arm))
    beam.left = side(beam.arms[0]) < 0 ? beam.arms[0] : beam.arms[1]
    beam.right = side(beam.arms[0]) < 0 ? beam.arms[1] : beam.arms[0]
    const stretch = (arm) => { const size = Math.hypot(...arm); return [arm[0] * (1 + s.reach / size), arm[1] * (1 + s.reach / size)] }
    beam.left = stretch(beam.left)
    beam.right = stretch(beam.right)
    beam.widths = [beam.left, beam.right].map((arm) => Math.abs(cross2(beam.direction, arm)))
  }
  const joined = (a, b) => (a.index + 1) % count === b.index || (b.index + 1) % count === a.index
  const local = (beam, [x, y]) => {
    const d = [x - beam.from[0], y - beam.from[1]]
    return [d[0] * beam.direction[0] + d[1] * beam.direction[1], cross2(beam.direction, d)]
  }
  const ribbon = (beam, point, margin = 0) => {
    const [along, across] = local(beam, point)
    const arm = across < 0 ? beam.left : beam.right
    const width = beam.widths[across < 0 ? 0 : 1]
    const slant = (arm[0] * beam.direction[0] + arm[1] * beam.direction[1]) / width
    const x = along - Math.min(Math.abs(across), width) * slant
    const past = (Math.max(-x, x - beam.length) - margin) * (width / Math.hypot(...arm))
    const over = Math.abs(across) - width
    return past > 0 && over > 0 ? Math.hypot(past, over) : Math.max(past, over)
  }
  const spine = (beam, [x, y]) => segmentDistance(x, y, ...beam.from, ...beam.to)

  const crossings = []
  for (const under of beams) for (const over of beams) {
    if (under.depth <= over.depth || joined(under, over)) continue
    const r = [under.to[0] - under.from[0], under.to[1] - under.from[1]]
    const q = [over.to[0] - over.from[0], over.to[1] - over.from[1]]
    const d = [over.from[0] - under.from[0], over.from[1] - under.from[1]]
    const t = cross2(d, q) / cross2(r, q)
    const w = cross2(d, r) / cross2(r, q)
    if (t <= 0 || t >= 1 || w <= 0 || w >= 1) continue
    const slope = (r[0] * over.direction[0] + r[1] * over.direction[1]) / cross2(over.direction, r)
    const along = (arm) => arm[0] * over.direction[0] + arm[1] * over.direction[1]
    const shift = (-over.widths[0] * slope - along(over.left) + over.widths[1] * slope - along(over.right)) / 2
    crossings.push({ under, over, x: t * under.length, y: w * over.length + shift, entersLeft: cross2(over.direction, r) > 0 })
  }

  const joints = beams.map((beam) => {
    const other = beams[(beam.index + 1) % count]
    const mine = [-beam.direction[0], -beam.direction[1]]
    const cosine = mine[0] * other.direction[0] + mine[1] * other.direction[1]
    const inner = [mine[0] + other.direction[0], mine[1] + other.direction[1]]
    const size = Math.hypot(...inner)
    const outward = [-inner[0] / size, -inner[1] / size]
    return { fan: cosine < s.fanCosine, outward, outer: cross2(beam.direction, outward) < 0 ? 'left' : 'right' }
  })
  const jointAt = (beam, end) => joints[end ? beam.index : (beam.index + count - 1) % count]
  const neighbour = (beam, end) => beams[(beam.index + (end ? 1 : count - 1)) % count]
  const covers = (other, beam) => other.rank > beam.rank && [0, 1].some((end) => neighbour(beam, end) === other && !jointAt(beam, end).fan)
  const armAt = (beam, x, name) => {
    let arm = beam[name]
    const size = Math.hypot(...arm)
    for (const end of [0, 1]) {
      const joint = jointAt(beam, end)
      if (!joint.fan) continue
      const weight = 1 - smoothstep(0, s.fanReach, end ? beam.length - x : x)
      const sign = name === joint.outer ? 1 : -1
      const length = size * (sign > 0 ? 1.05 : 0.7)
      arm = mixPoint(arm, [joint.outward[0] * sign * length, joint.outward[1] * sign * length], weight)
    }
    for (const { under, over } of crossings) {
      if (under !== beam) continue
      const away = ribbon(over, beam.at(x))
      const weight = 1 - smoothstep(s.turnFull, s.turnReach, away)
      if (weight === 0) continue
      const sine = Math.abs(cross2(beam.direction, over.direction))
      const sign = Math.sign(cross2(beam.direction, over.direction)) * (name === 'left' ? -1 : 1)
      const length = Math.min(size, beam.widths[name === 'left' ? 0 : 1] / sine) * 0.85
      arm = mixPoint(arm, [over.direction[0] * sign * length, over.direction[1] * sign * length], weight)
    }
    return arm
  }
  const limit = (beam, x, arm) => {
    const total = Math.hypot(...arm)
    const base = beam.at(x)
    let value = total
    for (const other of beams) {
      if (other === beam) continue
      let previous = null
      for (let i = 0; i <= 8; i++) {
        const u = (total * i) / 8
        const point = add(base, arm, i / 8)
        const beside = joined(beam, other)
        const covered = beside ? covers(other, beam) : other.depth < beam.depth
        const covering = beside || other.depth > beam.depth
        const free = covered
          ? ribbon(other, point, beside ? s.margin : 0) - (beside ? s.halo : s.squeeze)
          : covering ? 100
          : (spine(other, point) - Math.min(u, spine(beam, point))) / 2 - s.gap / 2
        if (previous && previous.free > 0 && free < 0) value = Math.min(value, mix(previous.u, u, previous.free / (previous.free - free)))
        value = Math.min(value, u + s.steepness * Math.max(0, free))
        previous = { u, free }
      }
    }
    return Math.max(0, value) / total
  }

  crossings.forEach((crossing, index) => { crossing.index = index })
  const pieces = []
  for (const beam of beams) {
    const reach = (crossing, sign) => {
      let x = crossing.x
      while (x > 0 && x < beam.length && ribbon(crossing.over, beam.at(x)) < s.brink) x += sign * 0.25
      return x
    }
    const stops = crossings.flatMap((crossing) => [
      crossing.under === beam && { crossing, from: reach(crossing, -1), to: reach(crossing, 1), role: 'under' },
      crossing.over === beam && { crossing, from: crossing.y, to: crossing.y, role: 'over' },
    ].filter(Boolean)).sort((a, b) => a.from - b.from)
    const neighbours = [beams[(beam.index + count - 1) % count], beams[(beam.index + 1) % count]]
    const [low, high] = neighbours.map((other, end) => {
      let x = end ? beam.length : 0
      if (covers(other, beam)) while (x >= 0 && x <= beam.length && ribbon(other, beam.at(x), s.margin) < s.halo) x += end ? -0.25 : 0.25
      return x
    })
    let from = low
    let start = null
    for (const stop of stops) {
      pieces.push({ beam, from, to: stop.from, start, end: stop })
      from = stop.to
      start = stop
    }
    pieces.push({ beam, from, to: high, start, end: null })
  }
  pieces.forEach((piece, index) => { piece.index = index })
  const ends = crossings.map((crossing) => {
    const at = (role) => {
      const { index } = pieces.find(({ end }) => end && end.crossing === crossing && end.role === role)
      return [`${index}e`, `${index + 1}s`]
    }
    return { under: at('under'), over: at('over') }
  })
  const wire = (mask) => {
    const mates = new Map()
    const pair = (a, b) => { mates.set(a, b); mates.set(b, a) }
    pieces.forEach((piece, i) => { if (!piece.end) pair(`${i}e`, `${(i + 1) % pieces.length}s`) })
    ends.forEach(({ under, over }, i) => {
      if ((mask >> i) & 1) { pair(under[0], over[1]); pair(under[1], over[0]) } else { pair(under[0], over[0]); pair(under[1], over[1]) }
    })
    const order = []
    let cursor = '0s'
    do {
      const index = Number(cursor.slice(0, -1))
      const forward = cursor.endsWith('s')
      order.push({ piece: pieces[index], forward })
      cursor = mates.get(`${index}${forward ? 'e' : 's'}`)
    } while (cursor !== '0s')
    return { mates, order }
  }
  const opposite = (side) => (side === 'left' ? 'right' : 'left')
  const ripple = (a, b, seed) => {
    const length = distance(a, b)
    const bumps = Math.floor(length / s.ripple)
    if (bumps < 1) return []
    const normal = [-(b[1] - a[1]) / length, (b[0] - a[0]) / length]
    return Array.from({ length: bumps * 2 }, (_, i) => {
      const sign = i % 2 ? -1 : 1
      return add(mixPoint(a, b, (i + 1) / (bumps * 2 + 1)), normal, sign * s.rippleHeight * (1 + 0.4 * noise(seed * 13 + i)))
    })
  }
  const remembered = new Map()
  const build = (mask) => {
    const { mates, order } = wire(mask)
    if (order.length !== pieces.length) return null
    const frontSide = (stop, before) => {
      const enters = stop.crossing.entersLeft ? 'left' : 'right'
      return before !== Boolean((mask >> stop.crossing.index) & 1) ? enters : opposite(enters)
    }
    const drawn = new Map()
    const strokes = (piece, count, first) => {
      const key = `${piece.index}|${count}|${first}`
      if (!remembered.has(key)) remembered.set(key, sketch(piece, count, first))
      return remembered.get(key)
    }
    const sketch = (piece, count, first) => {
      const { beam } = piece
      const step = (piece.to - piece.from) / count
      let side = first
      return Array.from({ length: count }, (_, i) => {
        const jitter = (k) => noise(beam.index * 97 + i * 7.3 + k * 31.7 + piece.from)
        const x = piece.from + (i + 0.5 + jitter(0) * s.wobble) * step
        const elbow = beam.at(x)
        const tipOf = (name, k) => { const arm = armAt(beam, x, name); return add(elbow, arm, limit(beam, x, arm) * (1 + jitter(k) * s.wobble)) }
        const points = [tipOf(side, 1), elbow, tipOf(opposite(side), 2)]
        side = opposite(side)
        return points
      })
    }
    const capped = (list) => list.flatMap((stroke, i) => {
      const following = list[i + 1]
      const head = i ? stroke.slice(-2, -1) : stroke.slice(0, -1)
      if (!following) return i ? stroke.slice(1) : stroke
      const [elbow, tip] = stroke.slice(-2)
      const [nextTip, nextElbow] = following
      const lean = [(tip[0] - elbow[0]) + (nextTip[0] - nextElbow[0]), (tip[1] - elbow[1]) + (nextTip[1] - nextElbow[1])]
      const reach = Math.hypot(...lean)
      if (reach < 3) return [...head, tip, nextTip]
      const out = [lean[0] / reach, lean[1] / reach]
      const offset = ((nextTip[0] - tip[0]) * out[0] + (nextTip[1] - tip[1]) * out[1]) / 2
      const radius = Math.min(Math.hypot(nextTip[0] - tip[0] - 2 * offset * out[0], nextTip[1] - tip[1] - 2 * offset * out[1]) / 2, reach / 2)
      const a = add(tip, out, offset - radius)
      const b = add(nextTip, out, -offset - radius)
      const middle = mixPoint(a, b, 0.5)
      const across = [(b[0] - a[0]) / 2, (b[1] - a[1]) / 2]
      const arc = [150, 120, 90, 60, 30].map((angle) => {
        const t = (angle * Math.PI) / 180
        return [middle[0] + across[0] * Math.cos(t) + out[0] * radius * Math.sin(t), middle[1] + across[1] * Math.cos(t) + out[1] * radius * Math.sin(t)]
      })
      return [...head, a, ...arc, b]
    })
    const pick = (piece, first, last) => {
      const under = piece.start?.role === 'under' && piece.end?.role === 'under'
      const ideal = Math.max(1, (piece.to - piece.from) / ((piece.beam.period * (under ? s.crowd : 1)) / 2))
      const fits = [Math.floor(ideal), Math.ceil(ideal), Math.floor(ideal) - 1, Math.ceil(ideal) + 1].filter((n) => n > 0)
      const options = fits.flatMap((n) => ['left', 'right'].map((side) => ({ n, side, final: n % 2 ? opposite(side) : side })))
        .filter(({ side, final }) => (!first || side === first) && (!last || final === last))
      return options.sort((a, b) => Math.abs(a.n - ideal) - Math.abs(b.n - ideal))
    }
    const facing = (beam, end) => {
      const other = neighbour(beam, end)
      if (!covers(beam, other)) return null
      const away = end ? other.direction : [-other.direction[0], -other.direction[1]]
      return cross2(beam.direction, away) < 0 ? 'left' : 'right'
    }
    const isFan = (piece, end) => !(end ? piece.end : piece.start) && jointAt(piece.beam, end).fan
    const constraint = (piece, end) => {
      const stop = end ? piece.end : piece.start
      if (stop) return stop.role === 'over' ? frontSide(stop, Boolean(end)) : null
      if (!isFan(piece, end)) return facing(piece.beam, end)
      const mate = drawn.get(pieces[(piece.index + (end ? 1 : pieces.length - 1)) % pieces.length])
      return mate ? (end ? mate.first : mate.last) : null
    }
    const cuts = (a, b, path) => {
      let hits = 0
      for (let i = 1; i < path.length; i++) if (segmentsCross(a, b, path[i - 1], path[i])) hits++
      return hits
    }
    const priority = (piece) => (piece.start?.role === 'under' || piece.end?.role === 'under' ? 10 : 0) - piece.beam.rank
    let cost = 0
    for (const piece of [...pieces].sort((a, b) => priority(a) - priority(b))) {
      const goals = [0, 1].map((end) => {
        if (isFan(piece, end)) return null
        const mate = mates.get(`${piece.index}${end ? 'e' : 's'}`)
        const other = drawn.get(pieces[Number(mate.slice(0, -1))])
        const mateIndex = Number(mate.slice(0, -1))
        const around = [mateIndex - 1, mateIndex, mateIndex + 1].map((index) => drawn.get(pieces[index])).filter(Boolean)
        return other && { point: mate.endsWith('s') ? other.points[0] : other.points.at(-1), paths: around.map(({ points }) => points) }
      })
      const trims = [0, 1].map((end) => (goals[end] ? [false, true] : [false]))
      const options = pick(piece, constraint(piece, 0), constraint(piece, 1)).slice(0, 4).flatMap(({ n, side, final }) =>
        trims[0].flatMap((head) => trims[1].map((tail) => {
          const list = strokes(piece, n, side).map((stroke) => [...stroke])
          if (head) list[0].shift()
          if (tail) list.at(-1).pop()
          if (list.some((stroke) => stroke.length < 2)) return null
          const points = capped(list)
          let links = 2.5 * Math.abs(n - (piece.to - piece.from) / (piece.beam.period / 2)) + 1.5 * (head + tail)
          goals.forEach((goal, end) => {
            if (!goal) return
            const own = end ? points.at(-1) : points[0]
            links += distance(goal.point, own) + 60 * [...goal.paths, points].reduce((sum, path) => sum + cuts(goal.point, own, path), 0)
          })
          return { list, points, links, first: side, last: final }
        }))).filter(Boolean).sort((a, b) => a.links - b.links)
      drawn.set(piece, options[0])
      cost += options[0].links
    }
    const chains = []
    order.forEach(({ piece, forward }, i) => {
      const list = forward ? drawn.get(piece).list : [...drawn.get(piece).list].reverse().map((stroke) => [...stroke].reverse())
      const previous = order[(i + order.length - 1) % order.length]
      const fused = isFan(piece, forward ? 0 : 1) && previous.forward === forward && previous.piece.index === (piece.index + (forward ? -1 : 1) + pieces.length) % pieces.length
      if (fused && chains.length) chains.at(-1).push(...list)
      else chains.push([...list])
    })
    const runs = chains.map(capped)
    const loop = runs.flatMap((run, i) => [...run, ...ripple(run.at(-1), runs[(i + 1) % runs.length][0], i)])
    return { cost, mask, loop }
  }
  let best = null
  for (let mask = 0; mask < 1 << crossings.length; mask++) {
    const candidate = build(mask)
    if (candidate && (!best || candidate.cost < best.cost)) best = candidate
  }
  return { ...best, pieces, crossings }
}

export const resample = (loop, step) => {
  const out = []
  let carry = 0
  for (let i = 0; i < loop.length; i++) {
    const a = loop[i]
    const b = loop[(i + 1) % loop.length]
    const span = distance(a, b)
    let t = carry
    while (t < span) { out.push(mixPoint(a, b, t / span)); t += step }
    carry = t - span
  }
  return out
}

export const smooth = (loop, sigma, step) => {
  const reach = Math.ceil((3 * sigma) / step)
  const weights = Array.from({ length: 2 * reach + 1 }, (_, i) => Math.exp(-0.5 * (((i - reach) * step) / sigma) ** 2))
  const total = weights.reduce((a, b) => a + b)
  const n = loop.length
  return loop.map((_, i) => {
    let x = 0
    let y = 0
    for (let k = -reach; k <= reach; k++) {
      const p = loop[(((i + k) % n) + n) % n]
      x += p[0] * weights[k + reach]
      y += p[1] * weights[k + reach]
    }
    return [x / total, y / total]
  })
}

export const relax = (loop, { distance: wanted, iterations, hold, bend, step }) => {
  const n = loop.length
  const x = Float64Array.from(loop, (p) => p[0])
  const y = Float64Array.from(loop, (p) => p[1])
  const hx = x.slice()
  const hy = y.slice()
  const skip = Math.ceil((wanted * 1.7) / step)
  const cell = wanted
  for (let round = 0; round < iterations; round++) {
    const grid = new Map()
    for (let i = 0; i < n; i++) {
      const key = Math.floor(x[i] / cell) * 4096 + Math.floor(y[i] / cell)
      const bucket = grid.get(key)
      if (bucket) bucket.push(i)
      else grid.set(key, [i])
    }
    const mx = new Float64Array(n)
    const my = new Float64Array(n)
    for (let i = 0; i < n; i++) {
      const cx = Math.floor(x[i] / cell)
      const cy = Math.floor(y[i] / cell)
      let fx = 0
      let fy = 0
      for (let a = cx - 1; a <= cx + 1; a++) for (let b = cy - 1; b <= cy + 1; b++) {
        const bucket = grid.get(a * 4096 + b)
        if (!bucket) continue
        for (const j of bucket) {
          const apart = Math.abs(i - j)
          if (Math.min(apart, n - apart) <= skip) continue
          const dx = x[i] - x[j]
          const dy = y[i] - y[j]
          const d = Math.hypot(dx, dy)
          if (d >= wanted || d === 0) continue
          const push = ((wanted - d) / wanted) ** 2 / d
          fx += dx * push
          fy += dy * push
        }
      }
      const f = Math.hypot(fx, fy)
      const cap = 0.35
      const scale = f > cap ? cap / f : 1
      const p = (i + n - 2) % n
      const q = (i + 2) % n
      const lx = (x[p] + x[q]) / 2 - x[i]
      const ly = (y[p] + y[q]) / 2 - y[i]
      mx[i] = fx * scale * 0.6 + lx * bend + (hx[i] - x[i]) * hold
      my[i] = fy * scale * 0.6 + ly * bend + (hy[i] - y[i]) * hold
    }
    for (let i = 0; i < n; i++) { x[i] += mx[i]; y[i] += my[i] }
  }
  return Array.from(x, (value, i) => [value, y[i]])
}

export const intersections = (loop) => intersectionSpots(loop).length

export const intersectionSpots = (loop) => {
  const n = loop.length
  const cell = 4
  const grid = new Map()
  const spots = []
  for (let i = 0; i < n; i++) {
    const a = loop[i]
    const b = loop[(i + 1) % n]
    const seen = new Set()
    for (let x = Math.floor(Math.min(a[0], b[0]) / cell); x <= Math.floor(Math.max(a[0], b[0]) / cell); x++)
      for (let y = Math.floor(Math.min(a[1], b[1]) / cell); y <= Math.floor(Math.max(a[1], b[1]) / cell); y++) {
        const key = x * 4096 + y
        const bucket = grid.get(key) ?? grid.set(key, []).get(key)
        for (const j of bucket) {
          if (seen.has(j) || j === i - 1 || (i === n - 1 && j === 0)) continue
          seen.add(j)
          const c = loop[j]
          const d = loop[(j + 1) % n]
          const r = [b[0] - a[0], b[1] - a[1]]
          const q = [d[0] - c[0], d[1] - c[1]]
          const o = [c[0] - a[0], c[1] - a[1]]
          const t = cross2(o, q) / cross2(r, q)
          const w = cross2(o, r) / cross2(r, q)
          if (t >= 0 && t <= 1 && w >= 0 && w <= 1) spots.push(a.map(Math.round).join())
        }
        bucket.push(i)
      }
  }
  return spots
}

function segmentsCross(a, b, c, d) {
  const r = [b[0] - a[0], b[1] - a[1]]
  const q = [d[0] - c[0], d[1] - c[1]]
  const o = [c[0] - a[0], c[1] - a[1]]
  const t = cross2(o, q) / cross2(r, q)
  const w = cross2(o, r) / cross2(r, q)
  return t > 0.001 && t < 0.999 && w >= 0 && w <= 1
}
