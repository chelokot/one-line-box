import { sceneAt } from './box.js'
import { fieldOf, trace } from './contour.js'
import { resample, smooth } from './thread.js'
import { rotation, compose } from './vector.js'

export const EXTENT = 320
export const loopsAt = (matrix, step = 0.6) => trace(fieldOf(sceneAt(matrix), EXTENT, step))
export const inked = (loop) => smooth(resample(loop, 0.8), 1.4, 0.8)
export const orient = (yaw, pitch, roll = 0) => compose(rotation([0, 0, 1], roll), compose(rotation([1, 0, 0], pitch), rotation([0, 1, 0], yaw)))
export const fromEye = (e) => {
  const u = Math.abs(e[1]) < 0.9 ? [0, 1, 0] : [1, 0, 0]
  const x = [u[1] * e[2] - u[2] * e[1], u[2] * e[0] - u[0] * e[2], u[0] * e[1] - u[1] * e[0]]
  const n = Math.hypot(...x)
  const a = x.map((v) => v / n)
  return [...a, e[1] * a[2] - e[2] * a[1], e[2] * a[0] - e[0] * a[2], e[0] * a[1] - e[1] * a[0], ...e]
}
