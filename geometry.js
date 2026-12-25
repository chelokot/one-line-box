import { clamp, mix, distance, cross2, multiply, multiplyTransposed } from './vector.js'

const RING = [[1, 1], [-1, 1], [-1, -1], [1, -1]]
export const SAMPLES = 64

export const EDGES = [0, 1, 2].flatMap((axis) =>
  RING.map(([signB, signK]) => ({ axis, b: (axis + 1) % 3, k: (axis + 2) % 3, signB, signK })),
)
export const signOn = (edge, axis) => (axis === edge.b ? edge.signB : edge.signK)
const vertexKey = (signs) => (signs[0] > 0 ? 1 : 0) + (signs[1] > 0 ? 2 : 0) + (signs[2] > 0 ? 4 : 0)
export const ENDS = EDGES.map((edge) =>
  [-1, 1].map((end) => {
    const signs = [0, 0, 0]
    signs[edge.axis] = end
    signs[edge.b] = edge.signB
    signs[edge.k] = edge.signK
    return vertexKey(signs)
  }),
)
export const findEdge = (axis, otherAxis, otherSign, thirdSign) =>
  EDGES.findIndex((edge) => edge.axis === axis && signOn(edge, otherAxis) === otherSign && signOn(edge, 3 - axis - otherAxis) === thirdSign)
export const SHARED = EDGES.map((_, i) => EDGES.map((_, j) => i !== j && ENDS[i].some((vertex) => ENDS[j].includes(vertex))))

export const createView = (orientation, p) => {
  const eye = multiplyTransposed(orientation, [0, 0, p.camera])
  const project = (x) => {
    const v = multiply(orientation, x)
    const scale = p.focal / (p.camera - v[2])
    return [p.canvas / 2 + v[0] * scale, p.canvas / 2 - v[1] * scale]
  }
  const half = p.halfSize
  const ridge = (axis, sign) => clamp((eye[axis] - sign * half[axis]) / p.ridgeSoftness, -1, 1)
  const plane = (axis, sign) => sign * half[axis] + p.bar * ridge(axis, sign)
  const height = (axis, sign) => sign * (eye[axis] - sign * half[axis])
  const visible = (axis, sign) => height(axis, sign) > 0
  const facing = eye.map((value) => (value >= 0 ? 1 : -1))

  const bars = EDGES.map((edge, index) => {
    const overB = eye[edge.b] - edge.signB * half[edge.b]
    const overK = eye[edge.k] - edge.signK * half[edge.k]
    const faceVisible = [overK > p.bar, overB < -p.bar, overK < -p.bar, overB > p.bar]
    const b = ridge(edge.b, edge.signB)
    const k = ridge(edge.k, edge.signK)
    const corner = RING.findIndex(([cornerB, cornerK]) => cornerB === b && cornerK === k)
    const face = corner >= 0 ? corner : Math.abs(b) < 1 ? (k > 0 ? 0 : 2) : b < 0 ? 1 : 3
    const forward = corner >= 0 ? [] : [RING[(face + 1) % 4]]
    const nextFace = corner >= 0 ? face : (face + 1) % 4
    if (faceVisible[nextFace]) forward.push(RING[(nextFace + 1) % 4])
    const backward = corner >= 0 ? [] : [RING[face]]
    const previousFace = (face + 3) % 4
    if (faceVisible[previousFace]) backward.push(RING[previousFace])
    const ring = (x, ringB, ringK) => {
      const point = [0, 0, 0]
      point[edge.axis] = x
      point[edge.b] = edge.signB * half[edge.b] + p.bar * ringB
      point[edge.k] = edge.signK * half[edge.k] + p.bar * ringK
      return project(point)
    }
    const low = plane(edge.axis, -1)
    const high = plane(edge.axis, 1)
    const truth = (x) => ring(x, b, k)
    const start = truth(low)
    const end = truth(high)
    const length = distance(start, end)
    const direction = [(end[0] - start[0]) / length, (end[1] - start[1]) / length]
    const normal = [-direction[1], direction[0]]
    const arms = [forward, backward]
    const across = (x, side) => {
      const tip = ring(x, ...arms[side].at(-1))
      return (tip[0] - start[0]) * normal[0] + (tip[1] - start[1]) * normal[1]
    }
    const middle = across(0, 0) >= across(0, 1) ? [0, 1] : [1, 0]
    const widths = middle.map((side) => [Math.abs(across(low, side)), Math.abs(across(high, side))])
    return {
      edge, index, low, high, truth, start, end, length, direction, normal, arms, ring,
      sideOf: (sign) => (sign > 0 ? middle[0] : middle[1]),
      width: (sign, t) => mix(...widths[sign > 0 ? 0 : 1], clamp(t, 0, 1)),
      rank: (visible(edge.b, edge.signB) ? 1 : 0) + (visible(edge.k, edge.signK) ? 1 : 0),
      push: null,
      ends: ENDS[index],
      cuts: [],
      threads: [],
      flats: [],
      dominated: new Map(),
    }
  })
  for (const bar of bars) {
    bar.point = (x) => {
      const base = bar.truth(x)
      if (!bar.push) return base
      const position = clamp((x - bar.low) / (bar.high - bar.low), 0, 1) * SAMPLES
      const i = Math.min(SAMPLES - 1, Math.floor(position))
      const rest = position - i
      return [base[0] + mix(bar.push[i][0], bar.push[i + 1][0], rest), base[1] + mix(bar.push[i][1], bar.push[i + 1][1], rest)]
    }
    bar.meet = (origin, direction) => {
      const along = cross2([origin[0] - bar.start[0], origin[1] - bar.start[1]], direction) / cross2(bar.direction, direction)
      return bar.inverse(along)
    }
    bar.inverse = (along) => {
      const a = along / bar.length
      const nearScale = distance(bar.truth(bar.low + 1e-4), bar.start)
      const farScale = distance(bar.truth(bar.high - 1e-4), bar.end)
      const ratio = Math.sqrt(nearScale / farScale)
      const t = a / (ratio + a * (1 - ratio))
      return mix(bar.low, bar.high, t)
    }
    bar.coordinates = ([x, y]) => {
      const dx = x - bar.start[0]
      const dy = y - bar.start[1]
      return [dx * bar.direction[0] + dy * bar.direction[1], dx * bar.normal[0] + dy * bar.normal[1]]
    }
  }
  return { eye, half, project, plane, height, visible, facing, bars, ridge }
}
