/** A row of a list by folder: a folder with all that is in it, or one thing. */
export type Leaf<T> = { depth: number; folder: string; name: string; all: T[] } | { depth: number; folder?: undefined; item: T }

type Node<T> = { folders: Map<string, Node<T>>; files: T[] }

/** Puts things with a path in their folders. */
export function nest<T extends { path: string }>(items: T[]) {
  const root: Node<T> = { folders: new Map(), files: [] }
  for (const item of items) {
    let at = root
    for (const part of item.path.replace(/\/$/, '').split('/').slice(0, -1)) {
      if (!at.folders.has(part)) at.folders.set(part, { folders: new Map(), files: [] })
      at = at.folders.get(part)!
    }
    at.files.push(item)
  }
  return root
}

/** One that only has another folder in it shares its row, and a folder that is `shut` hides what is in it. */
export function leaves<T>(root: Node<T>, shut: (folder: string) => boolean) {
  const inside = (node: Node<T>): T[] => [...[...node.folders.values()].flatMap(inside), ...node.files]
  const rows: Leaf<T>[] = []
  const walk = (node: Node<T>, before: string, depth: number) => {
    for (let [name, next] of [...node.folders].sort(([a], [b]) => (a.toLowerCase() < b.toLowerCase() ? -1 : 1))) {
      while (!next.files.length && next.folders.size === 1) {
        const [[more, only]] = next.folders
        ;[name, next] = [`${name}/${more}`, only]
      }
      const folder = before + name
      const node = next
      rows.push({ depth, folder, name, get all() { return inside(node) } })
      if (!shut(folder)) walk(next, `${folder}/`, depth + 1)
    }
    for (const item of node.files) rows.push({ depth, item })
  }
  walk(root, '', 0)
  return rows
}

export const tree = <T extends { path: string }>(items: T[], shut: (folder: string) => boolean) => leaves(nest(items), shut)
