/** Colors for code, one line at a time: a diff only has some lines, so nothing before them is known. */
export type Kind = '' | 'note' | 'text' | 'number' | 'word' | 'call' | 'type'
export type Piece = { text: string; kind: Kind; hit: boolean }

const c = 'abstract as async await break case catch class const constructor continue crate debugger declare def default defer delete do dyn else enum export extends extern false final finally fn for foreach from func function get go if impl implements import in instanceof interface internal is keyof let loop match mod module move mut namespace native new nil null object of operator out override package private protected pub public readonly record ref return satisfies sealed select self set static struct super switch template this throw throws trait true try type typealias typedef typeof undefined union unsafe use using val var virtual void when where while with yield bool boolean byte char double float int long short string unsigned usize i8 i16 i32 i64 u8 u16 u32 u64 f32 f64 str number any never unknown'
const hash = 'alias and as assert async await begin break case class continue def del do done elif else end ensure esac except export False fi finally for from function global if import in is lambda let local match module nil None nonlocal not or pass raise require rescue return self set source static then True true false null try unless until when while with yield resource variable output provider data FROM RUN COPY ADD CMD ENTRYPOINT ENV ARG WORKDIR EXPOSE USER'
const dash = 'add all alter and as asc begin between by case check column commit constraint create cross database default delete desc distinct do drop else elseif end exists false for foreign from full function grant group having if in index inner insert into is join key left like limit local nil not null offset on or order outer primary references repeat replace returning return right rollback select set table then true trigger union unique until update using values view when where while with'
const css = 'and from important import keyframes layer media not only property supports to'

type Family = { words: Set<string>; note: RegExp; any?: boolean }
const family = (words: string, note: RegExp, any = false): Family => ({ words: new Set(words.split(' ')), note, any })
const families = {
  c: family(c, /\/\/.*|\/\*.*?(?:\*\/|$)|^\s*\*(?:[\s/].*|$)|<!--.*?(?:-->|$)/y),
  hash: family(hash, /#.*/y),
  dash: family(dash, /--.*|\/\*.*?(?:\*\/|$)/y, true),
  css: family(css, /\/\*.*?(?:\*\/|$)|^\s*\*(?:[\s/].*|$)/y),
  mark: family('', /<!--.*?(?:-->|$)/y),
  json: family('true false null', /\/\/.*/y),
}
const ends: Record<keyof typeof families, string> = {
  c: 'ts tsx mts cts js jsx mjs cjs svelte vue astro java kt kts swift go rs c h cc cpp cxx hpp m mm cs dart scala php groovy gradle zig proto sol',
  hash: 'py pyi rb rake sh bash zsh fish yml yaml toml ini cfg conf env r pl ex exs tf nix jl cr graphql gitignore dockerfile makefile mk cmake properties',
  dash: 'sql lua hs elm',
  css: 'css scss sass less',
  mark: 'html htm xml svg plist xaml csproj',
  json: 'json jsonc json5',
}
const known = new Map(Object.entries(ends).flatMap(([name, all]) => all.split(' ').map((end) => [end, families[name as keyof typeof families]] as const)))

/** How to read a file, by its name. None for a kind nobody knows here. */
export const reads = (file: string) => known.get(file.slice(file.lastIndexOf('/') + 1).toLowerCase().split('.').pop()!)

/** Whether it is likely no text, so nobody can merge two versions of it and git keeps each one whole. */
export const heavy = (file: string) => !reads(file) && !/(^|\/)\.?[^./]+$|\.(md|txt|log|lock)$/i.test(file)

const text = /"(?:[^"\\]|\\.)*(?:"|$)|'(?:[^'\\]|\\.)*'|`(?:[^`\\]|\\.)*(?:`|$)/y
const number = /(?:0[xob][\da-f_]+|\d[\d_]*(?:\.\d+)?(?:e[+-]?\d+)?)[a-z%]*/iy
const word = /[\p{L}_$][\p{L}\p{M}\p{N}_$]*/uy
const MOST = 2000 // letters. A longer line is written by a program, and nobody reads it

/** A line in pieces with a kind each. `hit` are those between the two places, which can cut a word. */
export function pieces(line: string, lang?: Family, hit?: [number, number] | null): Piece[] {
  const all: Piece[] = []
  const put = (from: number, to: number, kind: Kind) => {
    const cuts = [from, ...(hit ?? []).filter((at) => at > from && at < to), to]
    for (let i = 1; i < cuts.length; i++) {
      const [start, end] = [cuts[i - 1], cuts[i]]
      if (start === end) continue
      const inside = !!hit && start >= hit[0] && end <= hit[1]
      const last = all.at(-1)
      if (last && last.kind === kind && last.hit === inside) last.text += line.slice(start, end)
      else all.push({ text: line.slice(start, end), kind, hit: inside })
    }
  }
  if (!lang || line.length > MOST) return put(0, line.length, ''), all
  let at = 0
  const take = (what: RegExp) => ((what.lastIndex = at), what.exec(line)?.[0])
  while (at < line.length) {
    let kind: Kind = ''
    let found = take(lang.note)
    if (found) kind = 'note'
    else if ((found = take(text))) kind = 'text'
    else if ((found = take(word))) {
      const after = line[at + found.length]
      if (lang.words.has(lang.any ? found.toLowerCase() : found) && line[at - 1] !== '.') kind = 'word'
      else if (after === '(' || (after === '!' && line[at + found.length + 1] === '(')) kind = 'call'
      else if (/^\p{Lu}.*\p{Ll}/u.test(found)) kind = 'type'
    } else if ((found = take(number))) kind = 'number'
    else found = line[at]
    put(at, (at += found.length), kind)
  }
  return all
}
