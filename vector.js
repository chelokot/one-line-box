export const clamp = (value, low, high) => Math.min(high, Math.max(low, value))
export const mix = (from, to, amount) => from + (to - from) * amount
export const smoothstep = (low, high, value) => {
  const t = clamp((value - low) / (high - low), 0, 1)
  return t * t * (3 - 2 * t)
}
export const mixPoint = (p, q, t) => [mix(p[0], q[0], t), mix(p[1], q[1], t)]
export const distance = (p, q) => Math.hypot(p[0] - q[0], p[1] - q[1])
export const cross2 = (a, b) => a[0] * b[1] - a[1] * b[0]

export const segmentDistance = (x, y, ax, ay, bx, by) => {
  const dx = bx - ax
  const dy = by - ay
  const lengthSquared = dx * dx + dy * dy
  const t = lengthSquared > 0 ? clamp(((x - ax) * dx + (y - ay) * dy) / lengthSquared, 0, 1) : 0
  return Math.hypot(x - ax - dx * t, y - ay - dy * t)
}

export const lineParameter = (origin, end, linePoint, lineDirection) => {
  const direction = [end[0] - origin[0], end[1] - origin[1]]
  const offset = [linePoint[0] - origin[0], linePoint[1] - origin[1]]
  return cross2(offset, lineDirection) / cross2(direction, lineDirection)
}

export const multiply = (m, v) => [
  m[0] * v[0] + m[1] * v[1] + m[2] * v[2],
  m[3] * v[0] + m[4] * v[1] + m[5] * v[2],
  m[6] * v[0] + m[7] * v[1] + m[8] * v[2],
]
export const multiplyTransposed = (m, v) => [
  m[0] * v[0] + m[3] * v[1] + m[6] * v[2],
  m[1] * v[0] + m[4] * v[1] + m[7] * v[2],
  m[2] * v[0] + m[5] * v[1] + m[8] * v[2],
]
export const compose = (m, n) => {
  const out = new Array(9)
  for (let r = 0; r < 3; r++)
    for (let c = 0; c < 3; c++) out[r * 3 + c] = m[r * 3] * n[c] + m[r * 3 + 1] * n[c + 3] + m[r * 3 + 2] * n[c + 6]
  return out
}
export const rotation = (axis, angle) => {
  const norm = Math.hypot(...axis)
  const [x, y, z] = axis.map((value) => value / norm)
  const c = Math.cos(angle)
  const s = Math.sin(angle)
  const k = 1 - c
  return [
    c + x * x * k, x * y * k - z * s, x * z * k + y * s,
    y * x * k + z * s, c + y * y * k, y * z * k - x * s,
    z * x * k - y * s, z * y * k + x * s, c + z * z * k,
  ]
}
