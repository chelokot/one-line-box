import { sceneAt } from './box.js'
import { fieldOf, trace } from './contour.js'
import { inked, orient, EXTENT } from './view.js'
const time = [0, 0, 0, 0, 0]
for (let n = 0; n < 60; n++) {
  const m = orient(n * 0.11, 0.5 + 0.4 * Math.sin(n / 9))
  const t = [performance.now()]
  const scene = sceneAt(m); t.push(performance.now())
  const field = fieldOf(scene, EXTENT, 1); t.push(performance.now())
  const loops = trace(field); t.push(performance.now())
  const line = inked(loops[0]); t.push(performance.now())
  t.push(performance.now())
  if (n > 9) for (let q = 0; q < 5; q++) time[q] += (t[q + 1] - t[q]) / 50
}
console.log('scene field trace ink difference', time.map((v) => v.toFixed(1)).join(' '))
