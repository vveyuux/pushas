import '@fontsource/anuphan/400.css'
import '@fontsource/anuphan/500.css'
import '@fontsource/anuphan/600.css'
import { mount } from 'svelte'
import './app.css'
import { api } from './api'
import App from './App.svelte'
import { start } from './theme.svelte'

// The macOS title bar is transparent, so the layout leaves room for the window buttons.
if (navigator.userAgent.includes('Mac')) {
  document.documentElement.classList.add('mac')
  // Before Tauri hears of it, whose zoom stops the page until it is done. Not when the pointer moved on, as everywhere on a Mac.
  let at = ''
  const spot = (e: MouseEvent) => `${e.clientX} ${e.clientY}`
  addEventListener('mousedown', (e) => (at = spot(e)), true)
  addEventListener('mouseup', (e) => {
    if (e.button || e.detail !== 2 || !(e.target as Element).hasAttribute?.('data-tauri-drag-region')) return
    e.stopImmediatePropagation()
    if (at === spot(e)) api.zoom()
  }, true)
}

// A key goes in when you press it, so its very edge can slip away from under the pointer. The click still counts.
let pressed: { key: HTMLElement; box: DOMRect } | undefined
addEventListener('pointerdown', (e) => {
  const key = (e.target as Element).closest<HTMLElement>('button, label')
  pressed = key && !e.button ? { key, box: key.getBoundingClientRect() } : undefined
}, true)
addEventListener('pointerup', ({ target, clientX: x, clientY: y }) => {
  if (!pressed || pressed.key.contains(target as Node)) return
  const { left, right, top, bottom } = pressed.box
  if (x >= left && x < right && y >= top && y < bottom) pressed.key.click()
}, true)

start()
mount(App, { target: document.getElementById('app')! })
