import { clamp, smoothstep } from './vector.js'

const REACH = 6
const BLOCK = 4
const BLEND = 2.4
const NECK = 0.7
const LEVELS = 128
const RETREAT = 15
const POCKET = 250
const FACE = 800
const BRIDGE = 1
const BARRIER = 30

export const fieldOf = ({ outside, capsules, passages }, extent, step) => {
  const columns = Math.floor((2 * extent) / step) + 1
  const values = new Float32Array(columns * columns)
  for (let j = 0; j < columns; j += BLOCK) for (let i = 0; i < columns; i += BLOCK) {
    const right = Math.min(columns, i + BLOCK)
    const bottom = Math.min(columns, j + BLOCK)
    const middle = -outside((i + BLOCK / 2) * step - extent, (j + BLOCK / 2) * step - extent)
    const far = Math.abs(middle) > 1.5 * BLOCK * step + REACH
    for (let y = j; y < bottom; y++) for (let x = i; x < right; x++) values[y * columns + x] = far ? middle : -outside(x * step - extent, y * step - extent)
  }
  const field = { values, columns, step, extent }
  stamp(field, capsules, (value, d) => {
    const blend = BLEND - Math.abs(d - value)
    return Math.min(value, d) - (blend > 0 ? (blend * blend) / (4 * BLEND) : 0)
  })
  stamp(field, passages, (value, d) => Math.max(value, -d))
  return [bridge, drain].reduce((previous, open) => open(invert(open(invert(previous)))), field)
}

const stamp = ({ values, columns, step, extent }, capsules, merge) => {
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
      values[n] = merge(values[n], d)
    }
  }
}

const invert = (field) => ({ ...field, values: field.values.map((value) => -value) })

const framed = ({ values, columns }) => {
  const mask = new Uint8Array(values.length)
  for (let n = 0; n < columns; n++) for (const cell of [n, values.length - 1 - n, n * columns, (n + 1) * columns - 1]) mask[cell] = 1
  return mask
}

const roomsOf = (field, level) => {
  const { values, columns } = field
  const beside = [1, -1, columns, -columns]
  const queue = new Int32Array(values.length)
  const visited = framed(field)
  const rooms = []
  let last = 0
  for (let start = 0; start < values.length; start++) {
    if (visited[start] || values[start] < level) continue
    const first = last
    queue[last++] = start
    visited[start] = 1
    for (let n = first; n < last; n++) for (const by of beside) {
      const cell = queue[n] + by
      if (visited[cell] || values[cell] < level) continue
      visited[cell] = 1
      queue[last++] = cell
    }
    if ((last - first) * field.step ** 2 > POCKET) rooms.push(queue.subarray(first, last))
    else last = first
  }
  return rooms
}

const bridge = (field) => {
  const { values, columns, step } = field
  const rooms = roomsOf(field, BRIDGE)
  const group = rooms.map((_, n) => n)
  const areas = rooms.map((room) => room.length * step ** 2)
  const owner = new Int32Array(values.length).fill(-1)
  const parent = new Int32Array(values.length).fill(-1)
  const frame = framed(field)
  const buckets = Array.from({ length: LEVELS + 1 }, () => [])
  const depth = (cell) => Math.floor(clamp((BRIDGE - values[cell]) / BARRIER, 0, 1) * LEVELS)
  const ties = []
  const visit = (from, floor) => {
    for (const by of [1, -1, columns, -columns]) {
      const cell = from + by
      if (frame[cell]) continue
      if (owner[cell] < 0) {
        owner[cell] = owner[from]
        parent[cell] = from
        buckets[Math.max(floor, depth(cell))].push(cell)
      } else if (group[owner[cell]] !== group[owner[from]]) {
        const [kept, merged] = [group[owner[from]], group[owner[cell]]]
        ties.push([from, cell])
        group.forEach((g, n) => { if (g === merged) group[n] = kept })
      }
    }
  }
  rooms.forEach((room, n) => { for (const cell of room) owner[cell] = n })
  const apart = () => group.some((g) => g !== group[0])
  if (!apart()) return field
  for (const room of rooms) for (const cell of room) visit(cell, 0)
  for (let level = 0; level <= LEVELS && apart(); level++) for (let n = 0; n < buckets[level].length && apart(); n++) visit(buckets[level][n], level)
  const total = areas.reduce((sum, area) => sum + area)
  const behind = (room, tie) => ties.reduce((sum, other) => {
    const ends = other.map((cell) => owner[cell])
    return other === tie || !ends.includes(room) ? sum : sum + behind(ends[0] === room ? ends[1] : ends[0], other)
  }, areas[room])
  const opened = values.slice()
  const reach = Math.ceil(BRIDGE / step)
  for (const tie of ties) {
    const beyond = behind(owner[tie[0]], tie)
    const width = BRIDGE * smoothstep(POCKET, FACE, Math.min(beyond, total - beyond))
    for (const start of tie) for (let cell = start; cell >= 0; cell = parent[cell]) {
      for (let j = -reach; j <= reach; j++) for (let i = -reach; i <= reach; i++) {
        const near = cell + j * columns + i
        if (near >= 0 && near < values.length) opened[near] = Math.max(opened[near], width - Math.hypot(i, j) * step)
      }
    }
  }
  return { ...field, values: opened }
}

const drain = (field) => {
  const { values, columns } = field
  const beside = [1, -1, columns, -columns]
  const seen = framed(field)
  const buckets = Array.from({ length: LEVELS + 1 }, () => [])
  const travelled = new Float32Array(values.length)
  const entrance = new Float32Array(values.length)
  const offer = (cell, neck, distance) => {
    seen[cell] = 1
    entrance[cell] = neck
    const free = values[cell]
    travelled[cell] = free > neck || distance > field.step ? distance : 0
    buckets[Math.floor((Math.min(neck, free) / NECK) * LEVELS + 1e-6)].push(cell)
  }
  const main = roomsOf(field, 0.9 * BRIDGE).reduce((p, q) => (q.length > p.length ? q : p))
  for (const cell of main) seen[cell] = 1
  for (const cell of main) for (const by of beside) if (!seen[cell + by] && values[cell + by] > 0) offer(cell + by, NECK, 0)
  const drained = values.map((value, cell) => (value > 0 && !seen[cell] ? -value : value))
  for (let level = LEVELS; level >= 0; level--) {
    for (let n = 0; n < buckets[level].length; n++) {
      const cell = buckets[level][n]
      const neck = Math.min(entrance[cell], values[cell])
      drained[cell] = Math.min(values[cell], (RETREAT * entrance[cell]) / (NECK * (1 + 1e-3) - entrance[cell]) - travelled[cell] - 1e-3)
      for (const by of beside) if (!seen[cell + by] && values[cell + by] > 0) offer(cell + by, neck, travelled[cell] + field.step)
    }
  }
  return { ...field, values: drained }
}

export const trace = ({ values, columns, step, extent }) => {
  const next = new Int32Array(values.length * 2).fill(-1)
  const heads = []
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
    const p = values[a] < 0
    const q = values[a + 1] < 0
    const u = values[a + columns] < 0
    const w = values[a + columns + 1] < 0
    if (p === q && q === u && u === w) continue
    const inside = [p, q, w, u]
    const c = [a, a + 1, a + columns + 1, a + columns]
    const starts = []
    const ends = []
    for (let e = 0; e < 4; e++) {
      const f = (e + 1) % 4
      if (inside[e] && !inside[f]) starts.push([e, edgeKey(c[e], c[f])])
      if (!inside[e] && inside[f]) ends.push([e, edgeKey(c[e], c[f])])
    }
    if (starts.length === 1) { next[starts[0][1]] = ends[0][1]; heads.push(starts[0][1]); continue }
    const joined = values[c[0]] + values[c[1]] + values[c[2]] + values[c[3]] < 0
    for (const [e, key] of starts) { next[key] = ends.find(([o]) => o === (joined ? e + 1 : e + 3) % 4)[1]; heads.push(key) }
  }
  const loops = []
  for (const start of heads) {
    if (next[start] < 0) continue
    const loop = []
    for (let key = start; next[key] >= 0;) {
      loop.push(point(key))
      const following = next[key]
      next[key] = -1
      key = following
    }
    loops.push(loop)
  }
  return loops.sort((a, b) => b.length - a.length)
}
