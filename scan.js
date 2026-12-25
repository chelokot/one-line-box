import { drawFrame } from './frame.js'
import { rotation, compose } from './vector.js'
export const viewOf = (yaw, pitch, roll = 0) => compose(rotation([0, 0, 1], (roll * Math.PI) / 180), compose(rotation([1, 0, 0], (pitch * Math.PI) / 180), rotation([0, 1, 0], (yaw * Math.PI) / 180)))
export const defects = (loops) => loops.slice(1).map((loop) => {
  let area = 0, x = 0, y = 0
  loop.forEach((p, i) => { const q = loop[(i + 1) % loop.length]; area += p[0] * q[1] - q[0] * p[1]; x += p[0]; y += p[1] })
  return { area: area / 2, x: x / loop.length, y: y / loop.length, size: loop.length }
})
if (process.argv[1].endsWith('scan.js')) {
  const [, , pitch, from, to, step] = process.argv.map(Number)
  const bad = []
  let total = 0
  for (let yaw = from; yaw < to; yaw += step) {
    total++
    try {
      const { loops } = drawFrame(viewOf(yaw, pitch))
      const main = Math.sign(defects([null, loops[0]])[0].area)
      if (loops.length > 1) bad.push(`${yaw.toFixed(1)}: ` + defects(loops).slice(0, 5).map((d) => `${Math.sign(d.area) === main ? 'ISLAND' : 'hole'}@${d.x.toFixed()},${d.y.toFixed()}(${Math.abs(d.area).toFixed()})`).join(' ') + (loops.length > 6 ? ` +${loops.length - 6}` : ''))
    } catch (e) { bad.push(`${yaw}: ${e.message}`) }
  }
  console.log('bad', bad.length, 'of', total); console.log(bad.join('\n'))
}
