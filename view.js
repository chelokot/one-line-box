import { sceneAt } from './box.js'
import { fieldOf, trace } from './contour.js'
import { resample, smooth } from './thread.js'
import { rotation, compose } from './vector.js'

export const EXTENT = 320
const CRUMB = 400
const areaOf = (loop) => Math.abs(loop.reduce((sum, [x, y], n) => { const [p, q] = loop[(n + 1) % loop.length]; return sum + (x * q - p * y) / 2 }, 0))
export const whole = (loops) => loops.filter((loop, n) => n === 0 || areaOf(loop) > CRUMB)
export const loopsAt = (matrix, step = 0.6) => whole(trace(fieldOf(sceneAt(matrix), EXTENT, step)))
export const inked = (loop) => smooth(resample(loop, 0.8), 1.4, 0.8)
export const orient = (yaw, pitch, roll = 0) => compose(rotation([0, 0, 1], roll), compose(rotation([1, 0, 0], pitch), rotation([0, 1, 0], yaw)))
export const fromEye = (e) => {
  const u = Math.abs(e[1]) < 0.9 ? [0, 1, 0] : [1, 0, 0]
  const x = [u[1] * e[2] - u[2] * e[1], u[2] * e[0] - u[0] * e[2], u[0] * e[1] - u[1] * e[0]]
  const n = Math.hypot(...x)
  const a = x.map((v) => v / n)
  return [...a, e[1] * a[2] - e[2] * a[1], e[2] * a[0] - e[0] * a[2], e[0] * a[1] - e[1] * a[0], ...e]
}
export const PATHS = {
  turn: (t) => compose(rotation([1, 0, 0], 0.5 + 0.13 * Math.sin(4 * Math.PI * t)), compose(rotation([0, 0, 1], 0.06 * Math.sin(2 * Math.PI * t + 1)), rotation([0, 1, 0], 2 * Math.PI * t + 0.52))),
  tumble: (t) => compose(rotation([1, 0, 0], 0.5 + 0.32 * Math.sin(2 * Math.PI * t)), compose(rotation([0, 0, 1], 0.2 * Math.sin(2 * Math.PI * t + 1)), rotation([0, 1, 0], 2 * Math.PI * t + 0.6))),
  roll: (t) => compose(rotation([0.35, 1, 0.3], 2 * Math.PI * t), compose(rotation([1, 0, 0], 0.55), rotation([0, 1, 0], 0.6))),
}
