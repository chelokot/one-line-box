export const createField = (size, step) => {
  const columns = Math.floor(size / step) + 1
  return { size, step, columns, energy: new Float64Array(columns * columns) }
}

const SHARPNESS = 0.9
const REACH = 9

export const clearField = (field) => field.energy.fill(0)

export const addCapsule = (field, ax, ay, bx, by, radiusA, radiusB) => {
  const { step, columns, energy } = field
  const reach = Math.max(radiusA, radiusB) + REACH
  const x0 = Math.max(0, Math.ceil((Math.min(ax, bx) - reach) / step))
  const x1 = Math.min(columns - 1, Math.floor((Math.max(ax, bx) + reach) / step))
  const y0 = Math.max(0, Math.ceil((Math.min(ay, by) - reach) / step))
  const y1 = Math.min(columns - 1, Math.floor((Math.max(ay, by) + reach) / step))
  const dx = bx - ax
  const dy = by - ay
  const lengthSquared = dx * dx + dy * dy
  for (let j = y0; j <= y1; j++) {
    const py = j * step - ay
    for (let i = x0; i <= x1; i++) {
      const px = i * step - ax
      let t = lengthSquared > 0 ? (px * dx + py * dy) / lengthSquared : 0
      t = t < 0 ? 0 : t > 1 ? 1 : t
      const ex = px - dx * t
      const ey = py - dy * t
      const gap = Math.sqrt(ex * ex + ey * ey) - radiusA - (radiusB - radiusA) * t
      if (gap < REACH) energy[j * columns + i] += Math.exp(-SHARPNESS * gap)
    }
  }
}

const level = (value) => (value > 0 ? -Math.log(value) / SHARPNESS : REACH + 3)

export const traceContours = (field) => {
  const { columns, step, energy } = field
  const values = new Float64Array(energy.length)
  for (let i = 0; i < energy.length; i++) values[i] = level(energy[i])
  const next = new Map()
  const point = new Map()
  const crossing = (a, b) => {
    const key = a < b ? a * 2 + (b - a === 1 ? 0 : 1) : b * 2 + (a - b === 1 ? 0 : 1)
    if (!point.has(key)) {
      const t = values[a] / (values[a] - values[b])
      const ax = a % columns
      const ay = (a - ax) / columns
      const bx = b % columns
      const by = (b - bx) / columns
      point.set(key, [(ax + (bx - ax) * t) * step, (ay + (by - ay) * t) * step])
    }
    return key
  }
  for (let j = 0; j < columns - 1; j++) {
    for (let i = 0; i < columns - 1; i++) {
      const a = j * columns + i
      const corners = [a, a + 1, a + columns + 1, a + columns]
      const inside = corners.map((corner) => values[corner] < 0)
      const count = inside[0] + inside[1] + inside[2] + inside[3]
      if (count === 0 || count === 4) continue
      const starts = []
      const ends = []
      for (let e = 0; e < 4; e++) {
        const f = (e + 1) % 4
        if (inside[e] && !inside[f]) starts.push([e, crossing(corners[e], corners[f])])
        if (!inside[e] && inside[f]) ends.push([e, crossing(corners[e], corners[f])])
      }
      if (starts.length === 1) next.set(starts[0][1], ends[0][1])
      else {
        const mean = (values[corners[0]] + values[corners[1]] + values[corners[2]] + values[corners[3]]) / 4
        for (const [edge, key] of starts) {
          const wanted = mean < 0 ? (edge + 1) % 4 : (edge + 3) % 4
          next.set(key, ends.find(([other]) => other === wanted)[1])
        }
      }
    }
  }
  const loops = []
  const seen = new Set()
  for (const start of next.keys()) {
    if (seen.has(start)) continue
    const loop = []
    let key = start
    while (!seen.has(key)) {
      seen.add(key)
      loop.push(point.get(key))
      key = next.get(key)
    }
    loops.push(loop)
  }
  return loops.sort((a, b) => b.length - a.length)
}
