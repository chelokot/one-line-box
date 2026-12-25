import { draw, defaults } from './plan.js'
import { createField, clearField, addCapsule, traceContours } from './contour.js'
const field = createField(1080, 1.5)
export const drawFrame = (orientation, params = defaults) => {
  const plan = draw(orientation, params)
  clearField(field)
  for (const stroke of plan.strokes) addCapsule(field, ...stroke)
  return { ...plan, loops: traceContours(field) }
}
