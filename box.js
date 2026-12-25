import { mix } from './vector.js'
import { frameAt } from './frame.js'
import { bendEdges } from './bends.js'
import { layRibbons } from './ribbons.js'
import { layStrokes } from './strokes.js'

export const style = {
  pitch: 10.5,
  half: [199.5, 126, 157.5],
  camera: 2000,
  corridor: 6.5,
  hairline: 1.8,
  beam: 11.8,
  depth: 0.32,
  stretch: 0.3,
  closed: 2.5,
  open: 6,
  thin: 38,
  gap: 5.5,
  skewSoftness: 0.2,
  wobble: 5,
  fan: 5,
  wander: 0.25,
  splay: 1.3,
  blunt: 3.5,
  hook: 0.15,
  lean: 1,
  spread: 0.7,
  upright: 0.1,
  spare: 25,
  steepness: 5,
  turn: 20,
  knot: 0.9,
  lid: 2,
  wall: 4.5,
  ease: 6,
  brim: 6,
  rim: 3,
}

const UNBORN = -3

export const sceneAt = (m, s = style) => {
  const capsules = []
  const pen = {
    add: (from, to, start, end, name) => capsules.push([...from, ...to, start, end, name]),
    born: (radius, grown) => mix(UNBORN, radius, grown),
  }
  const frame = frameAt(m, s)
  const bends = bendEdges(frame, s)
  layStrokes(frame, bends, layRibbons(frame, bends, pen, s), pen, s)
  const { outside, edges, faces } = frame
  return { outside, capsules, passages: [], edges, thickness: faces.map(({ thickness, seen }) => (seen ? thickness : -thickness)) }
}
