export const settle = (links) => {
  const parent = new Map()
  const rootOf = (node) => { let n = node; while (parent.has(n)) n = parent.get(n); return n }
  const tree = []
  const spare = []
  for (const link of [...links].sort((p, q) => q.weight - p.weight)) {
    const [a, b] = [rootOf(link.a), rootOf(link.b)]
    if (a === b) spare.push(link)
    else {
      parent.set(a, b)
      tree.push(link)
    }
  }
  const pathOf = (from, to, seen) => {
    if (from === to) return []
    for (const link of tree) {
      if (seen.has(link) || (link.a !== from && link.b !== from)) continue
      seen.add(link)
      const rest = pathOf(link.a === from ? link.b : link.a, to, seen)
      if (rest) return [link, ...rest]
    }
    return null
  }
  for (const link of tree) link.slack = Infinity
  for (const link of spare) {
    const path = pathOf(link.a, link.b, new Set())
    link.slack = Math.max(...path.map(({ weight }) => link.weight - weight))
    for (const used of path) used.slack = Math.min(used.slack, used.weight - link.weight)
  }
  return links
}
