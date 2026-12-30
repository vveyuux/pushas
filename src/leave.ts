import { cubicInOut, cubicOut, quadInOut } from 'svelte/easing'
import { prefersReducedMotion } from 'svelte/motion'

/** For what makes room or gives it back, with `transition:slide`. In many small steps, so nothing beside it jumps. */
export const smooth = { get duration() { return prefersReducedMotion.current ? 0 : 220 }, easing: cubicInOut }

/**
 * Makes room or gives it back like `slide`, and cuts nothing off on the way: a light shines further than what it is on.
 * Along `x` it also grows where it is.
 */
export function room(node: HTMLElement, { axis = 'y' }: { axis?: 'x' | 'y' } = {}) {
  const { width, height, marginRight } = getComputedStyle(node)
  const css =
    axis === 'x'
      ? (t: number) => `width: ${parseFloat(width) * t}px; margin-right: ${parseFloat(marginRight) * t}px; opacity: ${Math.min(1, t * 1.6)}; transform-origin: 0 50%; transform: scale(${0.7 + t * 0.3})`
      : (t: number) => `height: ${parseFloat(height) * t}px; opacity: ${t}`
  return { ...smooth, duration: smooth.duration, css }
}

/**
 * Comes up where it is, and goes out there. It has all of its room at once and the others glide away with `animate:flip`:
 * among things in lines, one that grows throws them from line to line.
 */
export const pop = (_: HTMLElement) => ({ duration: prefersReducedMotion.current ? 0 : 180, easing: cubicOut, css: (t: number) => `opacity: ${t}; transform: scale(${0.7 + t * 0.3})` })

/**
 * The bar of a box shows when what lies in it is longer than the box, see `.calm` in app.css. What only flies by doesn't count,
 * and nothing does while the box glides to its height.
 */
export function bar(box: HTMLElement) {
  const see = () => box.getAnimations().length || box.classList.toggle('long', (box.lastElementChild as HTMLElement).offsetHeight > box.clientHeight)
  const watch = new ResizeObserver(see)
  for (const it of [box, ...box.children]) watch.observe(it)
  box.addEventListener('transitionend', see)
  return () => (watch.disconnect(), box.removeEventListener('transitionend', see))
}

/**
 * What was started in here waits until all of it is drawn. The first time takes a while on a busy computer,
 * and an animation that runs meanwhile is over before anybody sees it.
 */
export function hold(node: Element, begun?: () => void) {
  const all = node.getAnimations({ subtree: true }).filter((motion) => motion.playState === 'running') // a record that stands still stays that way
  for (const motion of all) motion.pause()
  requestAnimationFrame(() =>
    requestAnimationFrame(() => {
      for (const motion of all) if (motion.playState === 'paused') motion.play()
      begun?.()
    }),
  )
}

const up: HTMLDialogElement[] = [] // the dialogs that are open, the last one is on top
let behind: HTMLElement[] = [] // what is inert for it

/**
 * Opens a dialog. Use as `{@attach show}`.
 * Not with `showModal`: that makes the page behind it inert at once, for which WebKit draws all of it again, and the window waits for that.
 * Here the page is inert once nothing moves anymore. What else a modal dialog does is right below.
 */
export function show(node: HTMLDialogElement) {
  for (const it of behind) if (it.contains(node)) it.inert = false // it opens in a window that another one is over, and takes the focus
  node.popover = 'manual' // over everything
  node.ariaModal = 'true'
  node.showPopover()
  node.open = true
  hold(node)
  up.push(node)
  const moves = () => node.getAnimations({ subtree: true }).some((motion) => motion.playState === 'running' && motion.effect?.getComputedTiming().endTime !== Infinity)
  const wait = () => void (moves() ? (timer = setTimeout(wait, 100)) : still())
  let timer = setTimeout(wait, 300)
  return () => {
    clearTimeout(timer)
    up.splice(up.indexOf(node), 1)
    still()
  }
}

/** All that is beside the one on top is inert. */
function still() {
  for (const it of behind) it.inert = it.matches('.away') // the page can be behind the opening screen by now
  behind = []
  for (let at: HTMLElement | null | undefined = up.at(-1); at && at !== document.body; at = at.parentElement)
    for (const it of at.parentElement?.children ?? []) if (it !== at && it instanceof HTMLElement && !it.inert) (it.inert = true), behind.push(it)
}

/** Only the one on top hears a press, until it goes. One beside it is on the dialog itself, as if on its backdrop. */
for (const kind of ['pointerdown', 'mousedown', 'click', 'dblclick', 'auxclick', 'contextmenu'] as const)
  addEventListener(
    kind,
    (e) => {
      const top = up.at(-1)
      const goes = top?.dataset.leaving !== undefined
      if (!top || (!goes && top.contains(e.target as Node))) return
      e.stopImmediatePropagation()
      e.preventDefault()
      if (!goes) top.dispatchEvent(new PointerEvent(kind, e))
    },
    true,
  )

/** Escape asks the one on top to close, if nothing in it took the key. */
addEventListener('keydown', (e) => {
  if (e.key !== 'Escape' || e.defaultPrevented || e.isComposing || !up.length) return
  e.preventDefault()
  up.at(-1)!.dispatchEvent(new Event('cancel', { cancelable: true }))
})

/** Dialogs go the way they came, just quicker. It begins slowly, so a late first frame takes nothing away. Use as `out:leave|global`. */
export function leave(node: HTMLElement) {
  if (node.contains(document.activeElement)) (document.activeElement as HTMLElement).blur() // not `inert`, for which it would be drawn again
  node.dataset.leaving = '' // fades the backdrop, which a transition can't reach
  // Asked for again on its way out, it stays: Svelte takes `inert` off then, and tells nobody.
  new MutationObserver((_, watch) => node.inert || (delete node.dataset.leaving, watch.disconnect())).observe(node, { attributeFilter: ['inert'] })
  const shrink = prefersReducedMotion.current ? 0 : 0.05
  return { duration: 200, easing: quadInOut, css: (t: number) => `opacity: ${t}; transform: scale(${1 - shrink + shrink * t})` }
}

/** A row that goes, or comes, for good. One that is only out of sight takes no time: `forGood` says which it is. */
export const row = (_: HTMLElement, forGood: () => boolean) => ({ duration: forGood() && !prefersReducedMotion.current ? 170 : 0, easing: cubicOut, css: (t: number) => `opacity: ${t}` })

/** For a list that just got its rows: they come in one after the other, as in History. */
export function arrive(list: HTMLElement) {
  if (prefersReducedMotion.current) return
  const look: Keyframe[] = [{ opacity: 0, transform: 'translateX(-14px)' }, {}]
  const rows = [...list.children].slice(0, 40)
  const step = Math.min(45, Math.max(10, 320 / rows.length)) // a few rows take their time, or nobody sees it
  for (const [i, row] of rows.entries()) row.animate(look, { duration: 340, delay: 60 + i * step, easing: 'cubic-bezier(0.23, 1, 0.32, 1)', fill: 'backwards' })
  hold(list)
}
