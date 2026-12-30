/** How long a tag can be. Longer ones don't fit on the button. */
export const MOST = 24

/** Client and client are one tag. */
export const same = (a: string, b: string) => a.toLowerCase() === b.toLowerCase()

type Tagged = { path: string; tags: string[] }

/** The tag under this name on these repos and no others, as what changes: the new tags of each repo, by path. */
export function group(repos: Tagged[], old: string, name: string, paths: string[]): Record<string, string[]> {
  const on = new Set(paths)
  return Object.fromEntries(
    repos.flatMap(({ path, tags }) => {
      const rest = tags.filter((tag) => !same(tag, old) && !same(tag, name))
      // The two become one, so a repo that had the other one keeps it.
      const keeps = !same(old, name) && tags.some((tag) => same(tag, name))
      // It stays where it was among the others.
      const at = tags.findIndex((tag) => same(tag, old) || same(tag, name))
      const next = on.has(path) || keeps ? rest.toSpliced(at < 0 ? rest.length : at, 0, name) : rest
      return next.join('\n') === tags.join('\n') ? [] : [[path, next]]
    }),
  )
}

/** Your tags in the order you gave them. Those you never moved come after that, the most used first. */
export function inOrder(names: string[], line: string[], repos: Tagged[]) {
  const uses: Record<string, number> = {}
  for (const { tags } of repos) for (const tag of tags) uses[tag] = (uses[tag] ?? 0) + 1
  const at = (name: string) => (line.includes(name) ? line.indexOf(name) : line.length)
  return [...names].sort((a, b) => at(a) - at(b) || (uses[b] ?? 0) - (uses[a] ?? 0) || a.localeCompare(b))
}

/** What a row has room for. The one you look at is always among them. */
export function few(tags: string[], looked?: string) {
  const first = tags.slice(0, FEW)
  return looked && tags.indexOf(looked) >= FEW ? [...first.slice(0, -1), looked] : first
}
export const FEW = 3

/** With one more tag, where you can see it. */
export const plus = (tags: string[], name: string) => tags.toSpliced(Math.min(tags.length, FEW - 1), 0, name)
