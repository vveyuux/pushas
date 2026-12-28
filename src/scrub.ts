const plain = (word: string) => word.replace(/[\\^$.*+?()[\]{}|/]/g, '\\$&')

/** Takes what is only yours out of an error, before anybody else reads it. `own` has the words by what they are, as `repo` or `account`. */
export function scrub(text: string, own: Record<string, (string | null | undefined)[]>) {
  // The longest first, as a folder has the name of its repo in it.
  const words = Object.entries(own)
    .flatMap(([kind, all]) => all.flatMap((word) => (word && word.length > 1 ? [{ kind, word }] : [])))
    .sort((a, b) => b.word.length - a.word.length)
  const hide = (paths: boolean) => {
    for (const { kind, word } of words)
      if (/[\\/]/.test(word) === paths) text = text.replace(new RegExp(`(?<![\\p{L}\\p{M}\\p{N}<])${plain(word)}(?![\\p{L}\\p{M}\\p{N}>])`, 'giu'), `<${kind}>`)
  }
  hide(true) // they can have spaces, which nothing below knows about
  text = text
    .replace(/\b(https?|ssh|git|file):\/\/[^\s'"“”]+/gi, '<link>')
    .replace(/[\w.-]+@[\w.-]+:[^\s'"“”]+/g, '<link>')
    .replace(/[^\s'"“”<>:=(]+@[^\s'"“”<>:,)]+/g, '<email>')
  hide(false)
  return text
    .replace(/(['"`“])(?!--)[^'"`“”\n]*(['"`”])/g, '$1…$2')
    .replace(/(?<![\w<>])([A-Za-z]:[\\/]|~?\/)[^\s'"“”:,]*/g, '<path>')
    .replace(/[^\s'"“”<>:,(/]+(\/[^\s'"“”<>:,)]+)+/g, '<path>')
    .replace(/(?<![\p{L}\p{M}\p{N}_<./-])(?!\d+(\.\d+)+)(?!(github|gitlab|bitbucket)\.\w)[\p{L}\p{M}\p{N}_-]+(\.[\p{L}\p{M}\p{N}_-]+)*\.[a-z]\w{0,9}(?![\w>])/giu, '<file>')
    .replace(/\b[0-9a-f]{7,64}\b/g, '<id>')
}
