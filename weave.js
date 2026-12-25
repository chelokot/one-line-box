import { clamp, mix, mixPoint, smoothstep, distance, segmentDistance } from './vector.js'
import { SHARED } from './geometry.js'

export const createWeaver = (view, p) => {
  const { bars, half } = view
  const strokes = []
  const put = (a, b, ra = p.radius, rb = ra) => strokes.push([a[0], a[1], b[0], b[1], ra, rb])
  const putPath = (path, radius) => { for (let i = 1; i < path.length; i++) put(path[i - 1], path[i], radius) }

  for (const bar of bars) {
    const span = 2 * half[bar.edge.axis]
    bar.ribs = Math.round(span / p.pitch)
    bar.pitch = span / bar.ribs
    bar.origin = -half[bar.edge.axis]
    bar.outline = (x, side) => {
      const truth = bar.truth(x)
      const base = bar.point(x)
      return [base, ...bar.arms[side].map(([b, k]) => {
        const q = bar.ring(x, b, k)
        return [q[0] + base[0] - truth[0], q[1] + base[1] - truth[1]]
      })]
    }
    const levels = Array.from({ length: 9 }, (_, i) => {
      const x = mix(bar.low, bar.high, i / 8)
      const step = distance(bar.truth(x - 0.005), bar.truth(x + 0.005)) * 100 * bar.pitch
      const segments = [0, 1].map((side) => {
        const outline = bar.outline(x, side)
        return outline.slice(1).map((next, m) => {
          const base = outline[m]
          const reach = distance(base, next)
          const rise = Math.abs((next[0] - base[0]) * bar.normal[0] + (next[1] - base[1]) * bar.normal[1])
          return { reach, rise, spacing: (step * rise) / Math.max(reach, 1e-6) }
        })
      })
      const leans = segments.map((arm) => arm.reduce((sum, { rise, spacing }) => sum + rise * spacing, 0) / Math.max(1e-6, arm.reduce((sum, { rise }) => sum + rise, 0)))
      const perpendicular = Math.max(Math.min(...leans), 0.6 * Math.max(...leans))
      const level = clamp(Math.log2(p.minimumSpacing / perpendicular), 0, 5)
      const base = Math.floor(level)
      const thinned = base + smoothstep(0, 0.36, level - base)
      const relaxed = base + smoothstep(0.36, 0.95, level - base)
      const radius = clamp(perpendicular * 2 ** relaxed * p.duty, p.minimumRadius, p.radius)
      const useful = segments.map((arm) => arm.reduceRight((length, { reach, spacing }) => {
        const presence = smoothstep(2 * radius + 2.2, 2 * radius + 5, spacing * 2 ** thinned)
        return mix(presence, 1, 1 - smoothstep(radius, 2.5 * radius, reach)) * (reach + length)
      }, 0))
      return [thinned, radius, ...useful]
    })
    const sampled = (channel) => (x) => {
      const position = clamp((x - bar.low) / (bar.high - bar.low), 0, 1) * 8
      const i = Math.min(7, Math.floor(position))
      return mix(levels[i][channel], levels[i + 1][channel], position - i)
    }
    bar.level = sampled(0)
    bar.radius = sampled(1)
    bar.useful = [sampled(2), sampled(3)]
    bar.spacing = (x) => bar.pitch * 2 ** bar.level(x)
  }

  const ribbonDistance = (bar, point) => {
    const [along, across] = bar.coordinates(point)
    const outside = Math.max(0, -along, along - bar.length)
    const over = Math.abs(across) - bar.width(across, along / bar.length)
    return outside > 0 ? Math.hypot(outside, Math.max(0, over)) : over
  }
  const spineDistance = (bar, [x, y]) => {
    if (bar.push) return Math.min(...visiblePath(bar).map(([a, b]) => segmentDistance(x, y, a[0], a[1], b[0], b[1])), 1e3)
    const [along, across] = bar.coordinates([x, y])
    return Math.hypot(Math.max(0, -along, along - bar.length), across)
  }
  const visiblePath = (bar) => {
    if (bar.path) return bar.path
    bar.path = []
    let from = bar.low
    for (const cut of [...mergedCuts(bar), { from: bar.high, to: bar.high }]) {
      const steps = 10
      const to = Math.min(cut.from, bar.high)
      if (to > from) for (let i = 0; i < steps; i++) bar.path.push([bar.point(mix(from, to, i / steps)), bar.point(mix(from, to, (i + 1) / steps))])
      from = Math.max(from, cut.to)
    }
    return bar.path
  }

  const limits = new Map()
  const limit = (bar, x, side) => {
    const key = `${bar.index}|${side}|${x}`
    if (limits.has(key)) return limits.get(key)
    const radius = bar.radius(x)
    const outline = bar.outline(x, side)
    const samples = []
    let total = 0
    for (let m = 1; m < outline.length; m++) {
      const span = distance(outline[m - 1], outline[m])
      const steps = Math.max(1, Math.ceil(span / 6))
      for (let q = m === 1 ? 0 : 1; q <= steps; q++) samples.push([mixPoint(outline[m - 1], outline[m], q / steps), total + (span * q) / steps])
      total += span
    }
    let value = Math.max(0, Math.min(total, bar.useful[side](x)) - radius)
    const base = outline[0]
    value = Math.min(value, p.steepness * Math.min(distance(base, bar.point(bar.low)), distance(base, bar.point(bar.high))) * 0.5)
    for (const other of bars) {
      if (other === bar) continue
      const dominated = bar.dominated.get(other.index)
      const adjacent = SHARED[bar.index][other.index]
      if (!adjacent && other.rank < bar.rank && !dominated) continue
      let previous = null
      for (const [point, u] of samples) {
        let free
        if (!adjacent && !dominated && other.rank > bar.rank) free = ribbonDistance(other, point) - radius - p.channel
        else {
          if (dominated?.role === 'over' && bar.threads.some((thread) => thread.x === x)) continue
          const share = dominated ? mix(0.5, dominated.role === 'over' ? 0.2 : 0.8, dominated.strength) : 0.5
          free = (1 - share) * spineDistance(other, point) - share * Math.min(u, spineDistance(bar, point)) - radius - p.channel / 2
          if (dominated?.role === 'under') free = Math.max(free, ribbonDistance(other, point) - radius - p.channel)
        }
        if (previous && previous.free > 0 && free < 0) value = Math.min(value, mix(previous.u, u, previous.free / (previous.free - free)))
        value = Math.min(value, u + p.steepness * Math.max(0, free))
        if (u >= value) break
        previous = { u, free }
      }
    }
    value = Math.max(0, value)
    limits.set(key, value)
    return value
  }

  const ribPath = (bar, x, side, length) => {
    const outline = bar.outline(x, side)
    const path = [outline[0]]
    let drawn = 0
    for (let m = 1; m < outline.length && drawn < length; m++) {
      const span = distance(outline[m - 1], outline[m])
      const part = Math.min(1, (length - drawn) / span)
      path.push(mixPoint(outline[m - 1], outline[m], part))
      drawn += span
    }
    return path
  }
  const place = (bar, x, c) => {
    const side = c >= 0 ? 0 : 1
    return ribPath(bar, x, side, Math.abs(c) * limit(bar, x, side)).at(-1)
  }
  const tip = (bar, x, side) => place(bar, x, side === 0 ? 1 : -1)
  const rib = (bar, x, from, to) => {
    const low = Math.min(from, to)
    const high = Math.max(from, to)
    if (high - low < 1e-9) return
    const radius = bar.radius(x)
    if (low >= 0) return putPath(partial(bar, x, 0, low, high), radius)
    if (high <= 0) return putPath(partial(bar, x, 1, -high, -low), radius)
    putPath(ribPath(bar, x, 0, high * limit(bar, x, 0)), radius)
    putPath(ribPath(bar, x, 1, -low * limit(bar, x, 1)), radius)
  }
  const partial = (bar, x, side, from, to) => {
    const reach = limit(bar, x, side)
    const head = ribPath(bar, x, side, from * reach)
    const whole = ribPath(bar, x, side, to * reach)
    return [head.at(-1), ...whole.slice(head.length - 1)]
  }

  const reachTip = (bar, x, side) => ribPath(bar, x, side, Math.max(0, bar.useful[side](x) - bar.radius(x))).at(-1)

  const pattern = (bar, x, level, markers) => {
    const size = 2 ** level
    const position = (x - bar.origin) / bar.pitch / size
    const cell = Math.floor(position)
    const sign = cell % 2 === 0 ? 1 : -1
    let c = sign
    for (const { x: at, weight } of markers) {
      const where = (at - bar.origin) / bar.pitch / size - cell
      if (where < 0 || where >= 1) continue
      const amount = position < cell + where ? 1 - smoothstep(0.6, 0.85, where) : smoothstep(0.15, 0.4, where)
      c = mix(c, -sign, amount * weight)
    }
    return c
  }
  const connector = (bar, x, markers) => {
    const level = bar.level(x)
    const base = Math.floor(level)
    let c = mix(pattern(bar, x, base, markers), pattern(bar, x, base + 1, markers), level - base)
    for (const flat of bar.flats) if (x > flat.from && x < flat.to) c = mix(c, flat.side === 0 ? 1 : -1, flat.weight)
    return c
  }

  const mergedCuts = (bar) => {
    const cuts = bar.cuts.filter((cut) => cut.to > cut.from).sort((a, b) => a.from - b.from)
    const merged = []
    for (const cut of cuts) {
      const last = merged.at(-1)
      if (last && cut.from <= last.to) {
        if (cut.to > last.to) { last.to = cut.to; last.after = cut.after }
      } else merged.push({ ...cut })
    }
    return merged
  }

  const weave = (bar) => {
    const pieces = []
    let from = bar.low
    let start = { kind: 'vertex' }
    for (const cut of mergedCuts(bar)) {
      if (cut.from > from) pieces.push({ from, to: cut.from, start, end: cut.before })
      from = cut.to
      start = cut.after
    }
    if (from < bar.high) pieces.push({ from, to: bar.high, start, end: { kind: 'vertex' } })

    for (const piece of pieces) {
      const tips = [piece.start.kind === 'tip' && piece.from, piece.end.kind === 'tip' && piece.to].filter((x) => x !== false)
      const threads = bar.threads.filter(({ x }) => x > piece.from - 0.02 && x < piece.to + 0.02)
      const markers = [...threads, ...tips.map((x) => ({ x, weight: 1 }))]
      const stops = new Set([piece.from, piece.to, ...threads.map(({ x }) => clamp(x, piece.from, piece.to))])
      for (let i = 0; i <= bar.ribs; i++) {
        const x = bar.origin + i * bar.pitch
        if (x > piece.from && x < piece.to) stops.add(x)
      }
      const xs = [...stops].sort((a, b) => a - b)
      const reach = distance(bar.point(piece.from), bar.point(piece.to))
      const loose = piece.start.kind === 'tip' || piece.end.kind === 'tip'
      const freedom = loose ? smoothstep(30, 60, reach) : 1
      const root = piece.start.kind === 'tip' ? piece.end : piece.start
      if (loose && reach < 30) {
        const x = root === piece.start ? piece.from : piece.to
        const far = root === piece.start ? piece.to : piece.from
        const chain = root.kind === 'link' ? [...root.target()] : []
        for (let i = 0; i <= 4; i++) chain.push(bar.point(mix(x, far, i / 4)))
        const total = chain.slice(1).reduce((sum, point, i) => sum + distance(chain[i], point), 0)
        let left = (total * reach) / 30
        for (let i = 1; i < chain.length && left > 0; i++) {
          const span = distance(chain[i - 1], chain[i])
          if (span > 0) put(chain[i - 1], mixPoint(chain[i - 1], chain[i], Math.min(1, left / span)), bar.radius(x))
          left -= span
        }
        continue
      }
      const values = xs.slice(1).map((x, i) => connector(bar, (xs[i] + x) / 2, markers) * freedom)
      if (piece.start.kind !== 'tip') values[0] = 0
      if (piece.end.kind !== 'tip') values[values.length - 1] = 0
      values.forEach((c, i) => put(place(bar, xs[i], c), place(bar, xs[i + 1], c), bar.radius(xs[i]), bar.radius(xs[i + 1])))
      for (let i = 1; i < xs.length - 1; i++) rib(bar, xs[i], values[i - 1], values[i])
      if (piece.start.kind === 'tip') rib(bar, xs[0], values[0], -values[0])
      if (piece.end.kind === 'tip') rib(bar, xs.at(-1), values.at(-1), -values.at(-1))
      for (const { x, weight, low, high } of threads) {
        const at = clamp(x, piece.from, piece.to)
        const i = Math.max(1, xs.findIndex((stop) => stop >= at))
        const near = [values[i - 1], values[Math.min(i, values.length - 1)]]
        rib(bar, at, Math.min(...near, low * weight), Math.max(...near, high * weight))
      }
      for (const [end, x] of [[piece.start, piece.from], [piece.end, piece.to]])
        if (end.kind === 'link') putPath([...end.target(), bar.point(x)], bar.radius(x))
    }
  }
  return { strokes, put, weave, tip, reachTip, limit }
}
