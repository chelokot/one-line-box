const SIDE = 640
const WIDTH = 1.56
const [SCROLL, LINE, PINCH] = [800, 33, 8]
const [INK, PAPER] = ['#16161a', '#fdfcf9']
const HEARD = { frame: 0, resized: 1, slid: 2, spin: 3, trace: 4, held: 5, dragged: 6, save: 7, scrolled: 8, chosen: 9, reset: 10 }

const [canvas, facts] = ['page', 'facts'].map((id) => document.getElementById(id))
const sliders = ['yaw', 'pitch', 'roll', 'a', 'b', 'c', 'zoom', 'width', 'pen'].map((id) => document.getElementById(id))
const buttons = ['spin', 'trace', 'reset', 'save'].map((id) => document.getElementById(id))
const shapes = [...document.querySelectorAll('#shapes button')]
const sides = ['a', 'b', 'c'].map((id) => document.getElementById(id))
const context = canvas.getContext('2d')
const text = (at, count) => new TextDecoder().decode(new Uint8Array(blood.memory.buffer, at >>> 0, count))
const numbers = (at, count) => new Float64Array(blood.memory.buffer, at >>> 0, count)
const line = () => new Float64Array(core.memory.buffer, core.points(), 3 * count)
let count = 0

const page = {
  page_now: () => performance.now(),
  page_draws(shape, at, size) {
    new Float64Array(core.memory.buffer, core.view(), size).set(numbers(at, size))
    count = core.draw(shape)
    return count
  },
  page_points: (at) => numbers(at, 3 * count).set(line()),
  page_paints(at, size, isClosed) {
    const points = numbers(at, 2 * size)
    const [width, height] = [canvas.clientWidth, canvas.clientHeight].map((v) => Math.round(v * devicePixelRatio))
    if (canvas.width !== width || canvas.height !== height) [canvas.width, canvas.height] = [width, height]
    const zoom = Math.min(width, height) / SIDE
    context.setTransform(1, 0, 0, 1, 0, 0)
    context.fillStyle = PAPER
    context.fillRect(0, 0, width, height)
    if (size === 0) return
    context.setTransform(zoom, 0, 0, zoom, width / 2, height / 2)
    context.strokeStyle = context.fillStyle = INK
    context.beginPath()
    for (let n = 0; n < size; n++) {
      if (isClosed && n === size / 2) {
        context.closePath()
        context.moveTo(points[2 * n], points[2 * n + 1])
      } else context.lineTo(points[2 * n], points[2 * n + 1])
    }
    context.closePath()
    context.fill()
    const missing = devicePixelRatio / zoom - WIDTH
    if (missing > 0) {
      context.lineWidth = missing
      context.stroke()
    }
    if (isClosed) return
    context.beginPath()
    context.arc((points[size - 2] + points[size]) / 2, (points[size - 1] + points[size + 1]) / 2, 3 * WIDTH, 0, 2 * Math.PI)
    context.fill()
  },
  page_slides(slider, value, at, size) {
    sliders[slider].valueAsNumber = value
    sliders[slider].nextElementSibling.textContent = text(at, size)
  },
  page_chooses(shape, least) {
    shapes.forEach((button, n) => button.setAttribute('aria-pressed', n === shape))
    sides.forEach((side) => { side.min = least })
  },
  page_presses: (button, isOn) => buttons[button].setAttribute('aria-pressed', isOn === 1),
  page_tells(at, size) { facts.textContent = text(at, size) },
  page_saves(name, nameSize, at, size) {
    const link = document.createElement('a')
    link.href = URL.createObjectURL(new Blob([text(at, size)], { type: 'image/svg+xml' }))
    link.download = text(name, nameSize)
    link.click()
    URL.revokeObjectURL(link.href)
  },
}

const [{ instance: { exports: core } }, { instance: { exports: blood } }] = await Promise.all([
  WebAssembly.instantiateStreaming(fetch('core.wasm')),
  WebAssembly.instantiateStreaming(fetch('page.wasm'), { env: page }),
])
blood.__wasm_call_ctors?.()
const desk = blood.opens()
const hears = (kind, a = 0, b = 0) => blood.hears(desk, HEARD[kind], a, b)

sliders.forEach((slider, n) => slider.addEventListener('input', () => hears('slid', n, slider.valueAsNumber)))
buttons.forEach((button) => button.addEventListener('click', () => hears(button.id)))
shapes.forEach((button, n) => button.addEventListener('click', () => hears('chosen', n)))
canvas.addEventListener('pointerdown', (event) => {
  canvas.setPointerCapture(event.pointerId)
  hears('held')
})
canvas.addEventListener('pointermove', (event) => {
  if (!canvas.hasPointerCapture(event.pointerId)) return
  const reach = 180 / Math.min(canvas.clientWidth, canvas.clientHeight)
  hears('dragged', event.movementX * reach, event.movementY * reach)
})
canvas.addEventListener('wheel', (event) => {
  event.preventDefault()
  const pixels = event.deltaY * (event.deltaMode === WheelEvent.DOM_DELTA_LINE ? LINE : 1) * (event.ctrlKey ? PINCH : 1)
  hears('scrolled', Math.exp(-pixels / SCROLL))
}, { passive: false })
new ResizeObserver(() => hears('resized')).observe(canvas)
const step = (now) => {
  hears('frame', now)
  requestAnimationFrame(step)
}
requestAnimationFrame(step)
