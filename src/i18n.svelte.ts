import { flushSync } from 'svelte'
import { answers, th } from './th'
import { spread } from './theme.svelte'

export type Language = 'en' | 'th'
export type Text = keyof typeof th
type Values = Record<string, string | number>

export const language = $state({
  now: (localStorage.getItem('language') ?? (navigator.language.startsWith('th') ? 'th' : 'en')) as Language,
})
document.documentElement.lang = language.now

export function setLanguage(next: Language, from: Element) {
  localStorage.setItem('language', next)
  spread(() => {
    document.documentElement.lang = next
    flushSync(() => (language.now = next))
  }, from)
}

const fill = (text: string, values: Values) => text.replace(/\{(\w+)\}/g, (hole, name) => String(values[name] ?? hole))

export const t = (text: Text, values: Values = {}) => fill(language.now === 'th' ? th[text] : text, values)

export const repoCount = (n: number) => (n === 1 ? t('1 repo') : t('{n} repos', { n }))

export const commitCount = (n: number) => (n === 1 ? t('1 commit') : t('{n} commits', { n: n.toLocaleString('en') }))

export const fileCount = (n: number) => (n === 1 ? t('1 file') : t('{n} files', { n: n.toLocaleString('en') }))

export function bytes(n: number) {
  if (n >= 1e9) return `${(n / 1e9).toFixed(1)} GB`
  if (n >= 1e6) return `${Math.round(n / 1e6)} MB`
  return `${Math.ceil(n / 1e3)} KB`
}

const patterns = Object.entries(answers).map(([english, thai]) => {
  const plain = english.replace(/[.*+?^$()|[\]\\]/g, '\\$&')
  return { pattern: new RegExp(`^${plain.replace(/\{(\w+)\}/g, '(?<$1>[^]+?)')}$`), thai }
})

const kind = /^\[(\w+)\] /

/** What an error from the Rust side is about, as `key` or `network`, when there is something to press for it. See `sync::tag`. */
export const kindOf = (error: unknown) => String(error).match(kind)?.[1] ?? ''

/** Translates an answer or error that the Rust side already wrote in English. */
export function answer(tagged: string) {
  const text = tagged.replace(kind, '')
  if (language.now === 'en') return text
  for (const { pattern, thai } of patterns) {
    const match = text.match(pattern)
    if (match) return fill(thai, match.groups ?? {})
  }
  return text
}
