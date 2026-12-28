// 5x7 dot letters. Each number is one row, its five bits are the dots from left to right.
export const glyphs: Record<string, number[]> = {
  A: [14, 17, 17, 31, 17, 17, 17], B: [30, 17, 17, 30, 17, 17, 30], C: [14, 17, 16, 16, 16, 17, 14],
  D: [30, 17, 17, 17, 17, 17, 30], E: [31, 16, 16, 30, 16, 16, 31], F: [31, 16, 16, 30, 16, 16, 16],
  G: [14, 17, 16, 23, 17, 17, 15], H: [17, 17, 17, 31, 17, 17, 17], I: [14, 4, 4, 4, 4, 4, 14],
  J: [7, 2, 2, 2, 2, 18, 12], K: [17, 18, 20, 24, 20, 18, 17], L: [16, 16, 16, 16, 16, 16, 31],
  M: [17, 27, 21, 21, 17, 17, 17], N: [17, 17, 25, 21, 19, 17, 17], O: [14, 17, 17, 17, 17, 17, 14],
  P: [30, 17, 17, 30, 16, 16, 16], Q: [14, 17, 17, 17, 21, 18, 13], R: [30, 17, 17, 30, 20, 18, 17],
  S: [15, 16, 16, 14, 1, 1, 30], T: [31, 4, 4, 4, 4, 4, 4], U: [17, 17, 17, 17, 17, 17, 14],
  V: [17, 17, 17, 17, 17, 10, 4], W: [17, 17, 17, 21, 21, 21, 10], X: [17, 17, 10, 4, 10, 17, 17],
  Y: [17, 17, 17, 10, 4, 4, 4], Z: [31, 1, 2, 4, 8, 16, 31],
  0: [14, 17, 19, 21, 25, 17, 14], 1: [4, 12, 4, 4, 4, 4, 14], 2: [14, 17, 1, 2, 4, 8, 31],
  3: [31, 2, 4, 2, 1, 17, 14], 4: [2, 6, 10, 18, 31, 2, 2], 5: [31, 16, 30, 1, 1, 17, 14],
  6: [6, 8, 16, 30, 17, 17, 14], 7: [31, 1, 2, 4, 8, 8, 8], 8: [14, 17, 17, 14, 17, 17, 14],
  9: [14, 17, 17, 15, 1, 2, 12], '.': [0, 0, 0, 0, 0, 0, 4], '/': [0, 1, 2, 4, 8, 16, 0],
  '-': [0, 0, 0, 14, 0, 0, 0], _: [0, 0, 0, 0, 0, 0, 31], '+': [0, 4, 4, 31, 4, 4, 0], '&': [12, 18, 20, 8, 21, 18, 13],
  "'": [4, 4, 8, 0, 0, 0, 0], ',': [0, 0, 0, 0, 4, 4, 8], ':': [0, 0, 4, 0, 4, 0, 0], '!': [4, 4, 4, 4, 4, 0, 4],
  '?': [14, 17, 1, 2, 4, 0, 4], '(': [2, 4, 8, 8, 8, 4, 2], ')': [8, 4, 2, 2, 2, 4, 8], '@': [14, 17, 1, 13, 21, 21, 14],
  '#': [10, 10, 31, 10, 31, 10, 10], '*': [0, 4, 21, 14, 21, 4, 0], '=': [0, 0, 31, 0, 31, 0, 0], '%': [24, 25, 2, 4, 8, 19, 3],
}

export const lit = (glyph: number[], row: number, column: number) => ((glyph[row] >> (4 - column)) & 1) === 1

/** Whether the dots can write all of it. Thai and other scripts use the normal font. */
export const writes = (text: string) => [...text.toUpperCase()].every((sign) => sign === ' ' || sign in glyphs)

/** The lit dots of a word on one grid, with a narrow gap for spaces. */
export function spell(word: string) {
  const dots: { column: number; row: number }[] = []
  let left = 0
  for (const char of word) {
    if (char === ' ') {
      left += 3
      continue
    }
    for (let i = 0; i < 35; i++) {
      const row = Math.floor(i / 5)
      if (lit(glyphs[char], row, i % 5)) dots.push({ column: left + (i % 5), row })
    }
    left += 6
  }
  return { dots, width: left - 1 }
}

/** The columns `spell` gives the numbers of a version that aren't the same in an older one. */
export function renewed(version: string, old: string) {
  const was = old.split('.')
  const columns = new Set<number>()
  let left = 0
  version.split('.').forEach((part, i) => {
    if (part !== was[i]) for (let column = 0; column < part.length * 6; column++) columns.add(left + column)
    left += (part.length + 1) * 6
  })
  return columns
}

/** An account label as a word the dots can draw. A long one becomes its first word. */
export function short(label: string) {
  const word = label.toUpperCase().replace(/[^A-Z0-9./]+/g, ' ').trim()
  return (word.length > 9 ? word.split(' ')[0].slice(0, 9) : word) || 'YOU'
}
