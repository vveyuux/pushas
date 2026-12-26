import { getCurrentWindow } from '@tauri-apps/api/window'
import { api } from './api'
import { drawIcon, icons } from './icons'

export type Theme = 'light' | 'dark'
export const looks = ['Ember', 'Ocean', 'Forest', 'Grape', 'Rose', 'Mono']

const system = matchMedia('(prefers-color-scheme: dark)')
/** A null theme follows the computer. */
export const style = $state({
  theme: localStorage.getItem('theme') as Theme | null,
  look: localStorage.getItem('look') ?? looks[0],
  icon: localStorage.getItem('icon') ?? icons[0].name,
  system: system.matches,
})
system.addEventListener('change', () => (style.system = system.matches))

export const isDark = () => (style.theme ? style.theme === 'dark' : style.system)

function apply() {
  const page = document.documentElement.dataset
  if (style.theme) page.theme = style.theme
  else delete page.theme
  page.look = style.look
}

/** The new colors spread over the app from the control that was pressed. */
export function spread(change: () => void, from: Element) {
  const { x, y, width, height } = from.getBoundingClientRect()
  const page = document.documentElement.style
  page.setProperty('--x', `${x + width / 2}px`)
  page.setProperty('--y', `${y + height / 2}px`)
  if (document.startViewTransition) document.startViewTransition(change)
  else change()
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

export async function setIcon(name: string, starting = false) {
  const canvas = document.createElement('canvas')
  drawIcon(canvas, icons.find((i) => i.name === name) ?? icons[0], 512)
  const png = await new Promise<Blob | null>((done) => canvas.toBlob(done))
  await api.setIcon([...new Uint8Array(await png!.arrayBuffer())], starting)
  style.icon = name
  localStorage.setItem('icon', name)
}

/** The running app forgets a chosen icon when it quits, so it is set again on every start. */
export function start() {
  apply()
  if (style.theme) getCurrentWindow().setTheme(style.theme)
  if (style.icon !== icons[0].name) setIcon(style.icon, true).catch(() => {})
}
