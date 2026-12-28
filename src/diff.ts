import type { Hunk, Part } from './api'

/** A row on the screen: the heading of a hunk with @, or a line with the sign git gives it. `at` is which line of the hunk it is, `mate` is the line it took the place of, or that took its. */
export type Line = { key: string; sort: string; text: string; hunk: number; at: number; old?: number; new?: number; mate?: string }

function hash(text: string) {
  let sum = 5381
  for (let i = 0; i < text.length; i++) sum = (sum * 33) ^ text.charCodeAt(i)
  return (sum >>> 0).toString(36)
}

/** Every line on its own. The keys are about what is in a hunk and not where, so the others keep theirs when one goes. */
export function lines(hunks: Hunk[]) {
  const all: Line[] = []
  const known = new Map<string, number>()
  hunks.forEach((hunk, at) => {
    const sum = hash(hunk.text)
    const twin = known.get(sum) ?? 0
    known.set(sum, twin + 1)
    const key = (n: number) => `${sum}.${twin}.${n}`
    all.push({ key: key(0), sort: '@', text: hunk.title, hunk: at, at: -1, old: hunk.old, new: hunk.new })
    let [old, now] = [hunk.old, hunk.new]
    let gone: Line[] = [] // taken out and not yet replaced
    let came = 0
    const rows = hunk.text.split('\n')
    if (rows.at(-1) === '') rows.pop()
    rows.forEach((row, n) => {
      const line: Line = { key: key(n + 1), sort: row[0] ?? ' ', text: row.slice(1).replace(/\r$/, ''), hunk: at, at: n }
      if (line.sort !== '+' && line.sort !== '\\') line.old = old++
      if (line.sort !== '-' && line.sort !== '\\') line.new = now++
      if (line.sort === '-') {
        if (came) [gone, came] = [[], 0]
        gone.push(line)
      } else if (line.sort === '+') {
        const mate = gone[came++]
        if (mate) [line.mate, mate.mate] = [mate.text, line.text]
      } else if (line.sort === ' ') [gone, came] = [[], 0]
      all.push(line)
    })
  })
  return all
}

/** A row with the old line on the left and the new one on the right. */
export type Pair = { key: string; sort: string; left?: Line; right?: Line }

/** Puts what went away next to what came for it. */
export function pairs(all: Line[]) {
  const rows: Pair[] = []
  let gone: Line[] = []
  let came: Line[] = []
  const flush = () => {
    for (let i = 0; i < Math.max(gone.length, came.length); i++) rows.push({ key: (gone[i] ?? came[i]).key, sort: '-', left: gone[i], right: came[i] })
    ;[gone, came] = [[], []]
  }
  all.forEach((line, i) => {
    if (line.sort === '-' && came.length) flush()
    if (line.sort === '-') gone.push(line)
    else if (line.sort === '+') came.push(line)
    else if (line.sort === '\\' && all[i - 1].sort !== ' ') (all[i - 1].sort === '-' ? gone : came).push(line)
    else flush(), rows.push({ key: line.key, sort: line.sort, left: line, right: line })
  })
  flush()
  return rows
}

/** Where a line is different from its mate, in whole words. Null when they have too little in common to say so. */
export function changed(text: string, mate: string): [number, number] | null {
  const short = Math.min(text.length, mate.length)
  let start = 0
  while (start < short && text[start] === mate[start]) start++
  let end = 0
  while (end < short - start && text[text.length - 1 - end] === mate[mate.length - 1 - end]) end++
  const word = /[\p{L}\p{M}\p{N}_]/u
  const inside = (line: string, at: number) => at > 0 && at < line.length && word.test(line[at - 1]) && word.test(line[at])
  while (inside(text, start) || inside(mate, start)) start--
  while (end && (inside(text, text.length - end) || inside(mate, mate.length - end))) end--
  const common = text.slice(0, start).trim().length + text.slice(text.length - end).trim().length
  return common * 3 < Math.max(text.trim().length, mate.trim().length) ? null : [start, text.length - end]
}

/** How many columns a line takes, with tabs of 4 and signs that are as wide as two. */
export function columns(text: string) {
  let at = 0
  for (const sign of text) at += sign === '\t' ? 4 - (at % 4) : sign > '\u2e80' ? 2 : 1
  return at
}

/** Lines that are the same on both sides, only those next to a clash. The number is how many are left out. */
export function around(parts: Part[], keep = 3) {
  return parts.map((part, at) => {
    if (!('same' in part)) return part
    const rows = part.same.split('\n')
    if (rows.at(-1) === '') rows.pop()
    const [before, after] = [at ? keep : 0, at < parts.length - 1 ? keep : 0]
    if (rows.length <= before + after + 1) return { top: rows, left: 0, end: [] as string[] }
    return { top: rows.slice(0, before), left: rows.length - before - after, end: after ? rows.slice(-after) : [] }
  })
}
