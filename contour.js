const REACH = 6
const BLOCK = 8
const BLEND = 2.4

export const fieldOf = ({ outside, capsules }, extent, step) => {
  const columns = Math.floor((2 * extent) / step) + 1
  const values = new Float32Array(columns * columns)
  for (let j = 0; j < columns; j += BLOCK) for (let i = 0; i < columns; i += BLOCK) {
    const right = Math.min(columns, i + BLOCK)
    const bottom = Math.min(columns, j + BLOCK)
    const middle = -outside((i + BLOCK / 2) * step - extent, (j + BLOCK / 2) * step - extent)
    const far = Math.abs(middle) > 1.5 * BLOCK * step + REACH
    for (let y = j; y < bottom; y++) for (let x = i; x < right; x++) values[y * columns + x] = far ? middle : -outside(x * step - extent, y * step - extent)
  }
  for (const [ax, ay, bx, by, ra, rb] of capsules) {
    const reach = Math.max(ra, rb) + REACH
    const dx = bx - ax
    const dy = by - ay
    const squared = dx * dx + dy * dy || 1e-12
    const low = (a, b) => Math.max(0, Math.ceil((Math.min(a, b) - reach + extent) / step))
    const high = (a, b) => Math.min(columns - 1, Math.floor((Math.max(a, b) + reach + extent) / step))
    for (let j = low(ay, by); j <= high(ay, by); j++) for (let i = low(ax, bx); i <= high(ax, bx); i++) {
      const px = i * step - extent - ax
      const py = j * step - extent - ay
      let t = (px * dx + py * dy) / squared
      t = t < 0 ? 0 : t > 1 ? 1 : t
      const d = Math.sqrt((px - dx * t) ** 2 + (py - dy * t) ** 2) - ra - (rb - ra) * t
      const n = j * columns + i
      const blend = BLEND - Math.abs(d - values[n])
      if (d < values[n]) values[n] = d
      if (blend > 0) values[n] -= (blend * blend) / (4 * BLEND)
    }
  }
  return { values, columns, step, extent }
}

export const trace = ({ values, columns, step, extent }) => {
  const next = new Map()
  const edgeKey = (a, b) => (a < b ? a * 2 + (b - a === 1 ? 0 : 1) : b * 2 + (a - b === 1 ? 0 : 1))
  const point = (key) => {
    const a = key >> 1
    const vertical = key & 1
    const b = a + (vertical ? columns : 1)
    const t = values[a] / (values[a] - values[b])
    const x = a % columns
    const y = (a - x) / columns
    return [(x + (vertical ? 0 : t)) * step - extent, (y + (vertical ? t : 0)) * step - extent]
  }
  for (let j = 0; j < columns - 1; j++) for (let i = 0; i < columns - 1; i++) {
    const a = j * columns + i
    const c = [a, a + 1, a + columns + 1, a + columns]
    const inside = [values[c[0]] < 0, values[c[1]] < 0, values[c[2]] < 0, values[c[3]] < 0]
    const count = inside[0] + inside[1] + inside[2] + inside[3]
    if (count === 0 || count === 4) continue
    const starts = []
    const ends = []
    for (let e = 0; e < 4; e++) {
      const f = (e + 1) % 4
      if (inside[e] && !inside[f]) starts.push([e, edgeKey(c[e], c[f])])
      if (!inside[e] && inside[f]) ends.push([e, edgeKey(c[e], c[f])])
    }
    if (starts.length === 1) { next.set(starts[0][1], ends[0][1]); continue }
    const joined = values[c[0]] + values[c[1]] + values[c[2]] + values[c[3]] < 0
    for (const [e, key] of starts) next.set(key, ends.find(([o]) => o === (joined ? e + 1 : e + 3) % 4)[1])
  }
  const loops = []
  const seen = new Set()
  for (const start of next.keys()) {
    if (seen.has(start)) continue
    const loop = []
    for (let key = start; !seen.has(key); key = next.get(key)) { seen.add(key); loop.push(point(key)) }
    loops.push(loop)
  }
  return loops.sort((a, b) => b.length - a.length)
}
