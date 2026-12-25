import { spawn } from 'node:child_process'
export const createImage = (size, background = [250, 249, 246]) => {
  const data = Buffer.alloc(size * size * 3)
  for (let i = 0; i < size * size; i++) data.set(background, i * 3)
  return { size, data }
}
export const strokeLoop = (image, loop, scale, halfWidth, color = () => [22, 22, 26], offset = [0, 0]) => {
  const { size, data } = image
  const cover = new Map()
  const reach = halfWidth + 1
  for (let i = 0; i < loop.length; i++) {
    const p = loop[i]
    const q = loop[(i + 1) % loop.length]
    const ax = p[0] * scale + offset[0], ay = p[1] * scale + offset[1], bx = q[0] * scale + offset[0], by = q[1] * scale + offset[1]
    const dx = bx - ax, dy = by - ay
    const squared = dx * dx + dy * dy || 1e-12
    for (let y = Math.max(0, Math.floor(Math.min(ay, by) - reach)); y <= Math.min(size - 1, Math.max(ay, by) + reach); y++)
      for (let x = Math.max(0, Math.floor(Math.min(ax, bx) - reach)); x <= Math.min(size - 1, Math.max(ax, bx) + reach); x++) {
        const px = x + 0.5 - ax, py = y + 0.5 - ay
        const t = Math.min(1, Math.max(0, (px * dx + py * dy) / squared))
        const alpha = Math.min(1, halfWidth + 0.5 - Math.hypot(px - dx * t, py - dy * t))
        const key = y * size + x
        if (alpha > 0 && alpha > (cover.get(key)?.[0] ?? 0)) cover.set(key, [alpha, i / loop.length])
      }
  }
  for (const [key, [alpha, t]] of cover) {
    const c = color(t)
    for (let m = 0; m < 3; m++) data[key * 3 + m] = data[key * 3 + m] * (1 - alpha) + c[m] * alpha
  }
}
export const encoder = (size, fps, output, extra = []) => {
  const process = spawn('ffmpeg', ['-y', '-loglevel', 'error', '-f', 'rawvideo', '-pix_fmt', 'rgb24', '-s', `${size}x${size}`, '-r', String(fps), '-i', '-', ...extra, output], { stdio: ['pipe', 'inherit', 'inherit'] })
  return {
    write: (image) => new Promise((resolve) => (process.stdin.write(image.data) ? resolve() : process.stdin.once('drain', resolve))),
    close: () => new Promise((resolve) => { process.on('close', resolve); process.stdin.end() }),
  }
}
export const hue = (t) => {
  const f = (n) => { const k = (n + t * 12) % 12; return Math.round(255 * (0.45 - 0.45 * 0.95 * Math.max(-1, Math.min(k - 3, 9 - k, 1)))) }
  return [f(0), f(8), f(4)]
}
