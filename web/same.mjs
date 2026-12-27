// Compares the core of the page with the proved one: every bit of every line, of every shape in turn, at random views.
// node web/same.mjs [HOW MANY]
import { spawnSync } from 'node:child_process'
import { readFileSync } from 'node:fs'

const VIEWS = Number(process.argv[2] ?? 1000)
const AT_ONCE = 20
const SHAPES = 6
const NUMBER = 8

const { instance: { exports: core } } = await WebAssembly.instantiate(readFileSync('build/web/core.wasm'))

const turned = () => {
  const [w, x, y, z] = Array.from({ length: 4 }, () => Math.sqrt(-2 * Math.log(1 - Math.random())) * Math.cos(2 * Math.PI * Math.random()))
  const s = 2 / (w * w + x * x + y * y + z * z)
  return [
    1 - s * (y * y + z * z), s * (x * y - z * w), s * (x * z + y * w),
    s * (x * y + z * w), 1 - s * (x * x + z * z), s * (y * z - x * w),
    s * (x * z - y * w), s * (y * z + x * w), 1 - s * (x * x + y * y),
    0.5 + 2 * Math.random(), 0.5 + Math.random(), 100 + 400 * Math.random(), 100 + 400 * Math.random(), 100 + 400 * Math.random(),
  ]
}

for (let done = 0; done < VIEWS; done += AT_ONCE) {
  const shape = done / AT_ONCE % SHAPES
  const views = Array.from({ length: Math.min(AT_ONCE, VIEWS - done) }, turned)
  const { stdout } = spawnSync('build/one-line-core', [shape], { input: Buffer.from(new Float64Array(views.flat()).buffer), maxBuffer: 2 ** 30 })
  let at = 0
  for (const view of views) {
    new Float64Array(core.memory.buffer, core.view(), view.length).set(view)
    const count = core.draw(shape)
    const line = Buffer.from(core.memory.buffer, core.points(), 3 * count * NUMBER)
    const end = at + NUMBER * (1 + 3 * count)
    if (Number(stdout.readBigUInt64LE(at)) !== count || !line.equals(stdout.subarray(at + NUMBER, end))) {
      console.log(`the lines of shape ${shape} differ at ${view}`)
      process.exit(1)
    }
    at = end
  }
}
console.log(`the page draws the same ${VIEWS} lines as the proved core, bit for bit`)
