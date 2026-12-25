import { loopsAt, inked } from './view.js'
import { judge } from './judge.js'
import { PATHS } from './film.js'
const [name = 'tumble', frames = '20'] = process.argv.slice(2)
let total = 0
for (let n = 0; n < Number(frames); n++) {
  const matrix = PATHS[name](n / Number(frames))
  const loops = loopsAt(matrix)
  const { missing, hollow, bare, fill, coverage } = judge(matrix, inked(loops[0]))
  const bad = missing.length > 0 || loops.length > 1
  total += bad
  console.log(String(n + 1).padStart(3), bad ? 'BAD ' : 'ok  ', `edges ${Math.round(coverage * 100)}% corners ${Math.round(fill * 100)}% bare ${bare.toFixed(0)}`, missing.join(', '), hollow.length ? `| hollow ${hollow.join(', ')}` : '')
}
console.log(`${total} of ${frames} bad`)
