export type Order = 'mine' | 'name' | 'latest' | 'tag'
type Listed = { path: string; tags: string[] }

/** The repos in line. They come by name, and those that are alike stay that way. */
export function inLine<T extends Listed>(repos: T[], by: Order, { mine, latest, tags }: { mine: string[]; /** When you last committed there. */ latest: Record<string, number>; /** In your order. */ tags: string[] }): T[] {
  if (by === 'name') return repos
  // shortcut: one that is new comes last in your own order, and so does one whose folder you moved.
  const spots = new Map((by === 'mine' ? mine : tags).map((it, i) => [it, i]))
  const spot = (it: string) => spots.get(it) ?? spots.size
  const place = { mine: (r: T) => spot(r.path), latest: (r: T) => -(latest[r.path] ?? 0), tag: (r: T) => Math.min(spots.size, ...r.tags.map(spot)) }[by]
  return repos.toSorted((a, b) => place(a) - place(b))
}

/** All paths, with one put where another is. What lies between them and isn't on screen stays with the one before it. */
export function put(paths: string[], path: string, at: string, after: boolean) {
  const rest = paths.filter((it) => it !== path)
  return rest.toSpliced(rest.indexOf(at) + +after, 0, path)
}
