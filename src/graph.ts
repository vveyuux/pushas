import type { Commit } from './api'

/** A line from a commit to its parent. It leaves in lane `a`, runs down `via` and arrives in lane `b`. */
export type Edge = { from: number; to: number; a: number; via: number; b: number; branch: number }

/** Gives each commit a lane, and a number for the branch that runs there. Children must come before their parents.
 * The branch of `head` is number 0 and always the first lane. */
export function lay(commits: Pick<Commit, 'id' | 'parents'>[], head?: string) {
  const lanes: number[] = []
  const branches: number[] = []
  const runs: number[] = [] // the branch in each lane
  let count = 0
  const edges: Edge[] = []
  const waiting: (string | null)[] = [] // the commit each lane runs to
  if (head) runs[waiting.push(head) - 1] = count++
  const open = new Map<string, Edge[]>() // lines that have not met their parent yet
  const free = () => {
    const at = waiting.indexOf(null)
    return at < 0 ? waiting.push(null) - 1 : at
  }
  commits.forEach(({ id, parents }, row) => {
    const found = waiting.indexOf(id)
    const lane = found < 0 ? free() : found
    if (found < 0) runs[lane] = count++
    branches.push(runs[lane])
    waiting.forEach((goal, i) => goal === id && (waiting[i] = null))
    for (const edge of open.get(id) ?? []) Object.assign(edge, { to: row, b: lane })
    open.delete(id)
    lanes.push(lane)
    parents.forEach((parent, n) => {
      const known = n ? waiting.indexOf(parent) : -1
      const via = !n ? lane : known < 0 ? free() : known
      if (n && known < 0) runs[via] = count++
      waiting[via] = parent
      // A parent older than the last commit here: the line runs off the end.
      const edge = { from: row, to: commits.length, a: lane, via, b: via, branch: runs[via] }
      edges.push(edge)
      open.set(parent, [...(open.get(parent) ?? []), edge])
    })
  })
  return { lanes, branches, edges }
}

/** The commits that one commit was built on, and itself. */
export function history<T extends Pick<Commit, 'id' | 'parents'>>(commits: T[], id: string) {
  const wanted = new Set([id])
  return commits.filter((c) => {
    if (!wanted.has(c.id)) return false
    c.parents.forEach((p) => wanted.add(p))
    return true
  })
}

/** Cuts a text at the searched words, so they can be marked. */
export function cut(text: string, words: string[]) {
  if (!words.length) return [{ text, hit: false }]
  const pattern = words.map((w) => w.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')).join('|')
  return text.split(new RegExp(`(${pattern})`, 'gi')).map((text, i) => ({ text, hit: i % 2 === 1 })).filter((p) => p.text)
}

/** The part of a long text around a searched word, on one line. */
export function excerpt(text: string, word: string) {
  const at = text.toLowerCase().indexOf(word)
  if (at < 0) return ''
  const from = Math.max(0, at - 24)
  const to = at + word.length + 60
  return `${from ? '…' : ''}${text.slice(from, to).trim()}${to < text.length ? '…' : ''}`.replace(/\s+/g, ' ')
}

export type Ref = { name: string; kind: 'branch' | 'remote' | 'tag' | 'head' }

/** Reads git's `HEAD -> refs/heads/main, tag: refs/tags/v1`. */
export function readRefs(refs: string): Ref[] {
  return refs
    .split(', ')
    .map((ref) => ref.replace(/^HEAD -> |^tag: /, ''))
    .filter((ref) => ref && !ref.endsWith('/HEAD'))
    .map((ref): Ref => {
      const [, kind, name] = ref.match(/^refs\/(heads|remotes|tags)\/(.+)$/) ?? []
      return { name: name ?? ref, kind: kind === 'heads' ? 'branch' : kind === 'remotes' ? 'remote' : kind === 'tags' ? 'tag' : 'head' }
    })
    // `origin/main` next to `main` says nothing new.
    .filter((ref, _, all) => ref.kind !== 'remote' || !all.some((r) => r.kind === 'branch' && ref.name.slice(ref.name.indexOf('/') + 1) === r.name))
}
