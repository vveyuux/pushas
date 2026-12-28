import { getCurrentWindow } from '@tauri-apps/api/window'
import { api } from './api'
import { drawIcon, icons } from './icons'
import { records } from './records'
import { music } from './sound.svelte'

export type Theme = 'light' | 'dark'
export const looks = ['Ember', 'Ocean', 'Forest', 'Grape', 'Rose', 'Mono']

export const mac = navigator.userAgent.includes('Mac')

const system = matchMedia('(prefers-color-scheme: dark)')
/** A null theme follows the computer. */
export const style = $state({
  theme: localStorage.getItem('theme') as Theme | null,
  look: localStorage.getItem('look') ?? looks[0],
  icon: localStorage.getItem('icon') ?? icons[0].name,
  /** The color of the record that plays goes over the look. */
  follow: localStorage.getItem('follow') === 'on',
  /** Its place in the menu bar of a Mac. */
  bar: mac && localStorage.getItem('bar') !== 'off',
  system: system.matches,
})
system.addEventListener('change', () => (style.system = system.matches))

export const isDark = () => (style.theme ? style.theme === 'dark' : style.system)

function apply() {
  const page = document.documentElement.dataset
  if (style.theme) page.theme = style.theme
  else delete page.theme
  page.look = style.look
  delete page.blend // these colors spread, they don't blend
}

let turning: ViewTransition | undefined // the last one, a quick second click ends the one before

/** The new colors spread over the app from the control that was pressed, as far as the corner that is farthest away. Every frame of it draws the whole app. */
export function spread(change: () => void, from: Element) {
  const box = from.getBoundingClientRect()
  const [x, y] = [box.x + box.width / 2, box.y + box.height / 2]
  const page = document.documentElement.style
  page.setProperty('--x', `${x}px`)
  page.setProperty('--y', `${y}px`)
  page.setProperty('--far', `${Math.hypot(Math.max(x, innerWidth - x), Math.max(y, innerHeight - y))}px`)
  if (!document.startViewTransition) return change()
  document.documentElement.dataset.still = ''
  const turn = (turning = document.startViewTransition(change))
  // Only after the last picture, as it makes the browser look at every element again.
  turn.finished.finally(() => turn === turning && delete document.documentElement.dataset.still)
}

export async function setTheme(theme: Theme | null, from: Element) {
  if (theme) localStorage.setItem('theme', theme)
  else localStorage.removeItem('theme')
  // The title bar and native dialogs. The page must not follow them before its own colors spread.
  const native = () => getCurrentWindow().setTheme(theme).catch(() => {})
  if (!theme) await native()
  spread(() => {
    style.theme = theme
    apply()
    if (theme) native()
  }, from)
}

export function setLook(look: string, from: Element) {
  localStorage.setItem('look', look)
  spread(() => {
    style.look = look
    apply()
  }, from)
}

export function setFollow(on: boolean) {
  localStorage.setItem('follow', on ? 'on' : 'off')
  style.follow = on
}

export function setBar(on: boolean) {
  localStorage.setItem('bar', on ? 'on' : 'off')
  style.bar = on
}

export async function setIcon(name: string) {
  const canvas = document.createElement('canvas')
  drawIcon(canvas, icons.find((i) => i.name === name) ?? icons[0], 512)
  const png = await new Promise<Blob | null>((done) => canvas.toBlob(done))
  await api.setIcon([...new Uint8Array(await png!.arrayBuffer())])
  style.icon = name
  localStorage.setItem('icon', name)
}

/** The system forgets a chosen icon when the app quits, so it is set again on every start. */
export function start() {
  apply()
  $effect.root(() => {
    let heard = false
    $effect(() => {
      const { style: css, dataset: page } = document.documentElement
      const { color } = records.find((r) => r.id === music.track)!
      page.blend = ''
      heard ||= music.on
      // It stays while the record only stands still. Every new color draws the whole app again, and a stop would stutter.
      if (style.follow && heard) {
        css.setProperty('--record', color)
        page.tuned = ''
      } else delete page.tuned
    })
  })
  if (style.theme) getCurrentWindow().setTheme(style.theme)
  if (style.icon !== icons[0].name) setIcon(style.icon).catch(() => {})
}
