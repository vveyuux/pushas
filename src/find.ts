const plain = (word: string) => word.replace(/[\\^$.*+?()[\]{}|/]/g, '\\$&')

/** Where in the text a word is: at its start 0, at the start of another one 1, inside one 2, not at all 9. */
const spot = (text: string, word: string) =>
  text.startsWith(word) ? 0 : !text.includes(word) ? 9 : new RegExp(`[^\\p{L}\\p{M}\\p{N}]${plain(word)}`, 'u').test(text) ? 1 : 2

/** What has every word of the question in it, the best first. `label` counts more than what is said in `also`. */
export function find<T extends { label: string; also: string }>(all: T[], question: string): T[] {
  const words = question.toLowerCase().split(/\s+/).filter(Boolean)
  if (!words.length) return all
  return all
    .map((it) => {
      const [label, also] = [it.label.toLowerCase(), it.also.toLowerCase()]
      const far = words.map((word) => Math.min(spot(label, word), spot(also, word) + 3))
      return { it, long: label.length, far: Math.max(...far) < 9 ? far.reduce((a, b) => a + b) : -1 }
    })
    .filter(({ far }) => far >= 0)
    .sort((a, b) => a.far - b.far || a.long - b.long)
    .map(({ it }) => it)
}

/** The text in pieces, and which of them the question asks for. */
export function pieces(text: string, question: string) {
  const words = question.split(/\s+/).filter(Boolean).map(plain)
  return words.length ? text.split(new RegExp(`(${words.join('|')})`, 'iu')).map((part, i) => ({ part, hit: i % 2 === 1 })) : [{ part: text, hit: false }]
}
