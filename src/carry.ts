import { cubicInOut, cubicOut } from 'svelte/easing'
import { prefersReducedMotion } from 'svelte/motion'
import { play } from './sound.svelte'

/** Where something lies when nothing in its box is on its way. */
export function spot(node: HTMLElement) {
  const box = node.offsetParent as HTMLElement
  const { left, top } = box.getBoundingClientRect()
  return { left: left + box.clientLeft - box.scrollLeft + node.offsetLeft, top: top + box.clientTop - box.scrollTop + node.offsetTop, width: node.offsetWidth, height: node.offsetHeight }
}

/** The place among `all`, which lie in lines, for the one at `from` while the pointer is here. It is the same place until the pointer is well over another. */
export function placeAt(all: HTMLElement[], from: number, x: number, y: number) {
  const spots = all.map(spot)
  const mine = spots[from]
  const off = (s: typeof mine) => Math.max(s.left - x, x - s.left - s.width, 0) + 4 * Math.max(s.top - y, y - s.top - s.height, 0)
  const to = spots.reduce((best, s, i) => (off(s) < off(spots[best]) ? i : best), from)
  const { left, width, top } = spots[to]
  // Only once it would lie under the pointer there, or the two would go to and fro.
  if (top === mine.top && (to > from ? x < left + width - mine.width : x > left + mine.width)) return from
  return to
}

type Pose = { x: number; y: number; lean: number; size: number }
type Place = () => HTMLElement | null | undefined
const pose = (held: HTMLElement, { x, y, lean, size }: Pose) => (held.style.transform = `translate(${x}px, ${y}px) rotate(${lean}deg) scale(${size})`)

/** A copy of a tag over everything, burning, right on top of it. */
function lift(lamp: HTMLElement, from: DOMRect) {
  const held = document.createElement('div')
  held.className = 'carried'
  const copy = lamp.cloneNode(true) as HTMLElement
  copy.classList.add('lit')
  copy.style.zoom = `${from.height / parseFloat(getComputedStyle(lamp).height)}` // it can lie in something that is zoomed
  held.append(copy)
  Object.assign(held.style, { left: `${from.left}px`, top: `${from.top}px`, width: `${from.width}px` })
  held.style.setProperty('--color', lamp.style.getPropertyValue('--color'))
  ;(lamp.closest('dialog') ?? document.body).append(held) // a dialog is over everything else
  return held
}

/** Brings the copy down on the tag it becomes. That is asked for in every frame, as it can still be on its way too. */
function down(held: HTMLElement, from: DOMRect, start: Pose, place: Place, end: () => void, time = (far: number) => Math.min(210, 100 + far * 0.3), ease = cubicOut, hop = 0) {
  const copy = held.firstElementChild as HTMLElement
  let began = 0
  let lasts = 0
  let small: HTMLElement | undefined
  let number: HTMLElement | undefined
  let wide = 0
  const step = (now: number) => {
    const real = place()
    const to = real ? spot(real) : from
    const size = to.height / from.height
    // Their left ends meet, as the names begin there.
    const x = to.left - from.left - (from.width * (1 - size)) / 2
    const y = to.top - from.top - (from.height * (1 - size)) / 2
    if (!began) {
      began = now
      lasts = prefersReducedMotion.current ? 0 : time(Math.hypot(x - start.x, y - start.y))
      copy.classList.toggle('lit', !!real?.matches('.lit'))
      number = copy.querySelector('small') ? undefined : (real?.querySelector('small')?.cloneNode(true) as HTMLElement | undefined)
      if (number) {
        wide = parseFloat(getComputedStyle(copy).width) // as it is without the zoom
        ;(copy.firstElementChild as HTMLElement).style.flexShrink = '0'
        copy.append(number)
      }
      // On a repo it is not only shrunk: it has other letters. That one comes up over this one.
      if (real?.matches('.small')) {
        small = real.cloneNode(true) as HTMLElement
        small.classList.remove('hollow')
        Object.assign(small.style, { position: 'absolute', left: '0', top: '50%', transformOrigin: '0 50%', transform: `translateY(-50%) scale(${1 / size})` })
        held.append(small)
      }
    }
    const t = lasts ? Math.min(1, (now - began) / lasts) : 1
    const way = ease(t)
    const mix = (a: number, b: number) => a + (b - a) * way
    pose(held, { x: mix(start.x, x), y: mix(start.y, y) - hop * Math.sin(Math.PI * way), lean: start.lean * (1 - way), size: mix(start.size, size) })
    if (number) (number.style.opacity = `${Math.max(0, way * 2 - 1.15)}`), (copy.style.width = `${wide + ((real?.offsetWidth ?? wide) - wide) * Math.min(1, way * 1.8)}px`) // first the room for it
    if (small) (small.style.opacity = `${Math.min(1, way * 3)}`), (copy.style.opacity = `${Math.min(1, 1.6 - way * 2)}`)
    if (t > 0.45 || !hop) held.classList.add('down')
    if (t < 1) return void requestAnimationFrame(step)
    end()
    requestAnimationFrame(() => held.remove()) // by then the real one is drawn
  }
  requestAnimationFrame(step)
}

/** Its light goes out and it falls away. */
function gone(held: HTMLElement, now: Pose, end: () => void) {
  held.classList.add('down')
  held.firstElementChild!.classList.remove('lit')
  const fall = held.animate({ opacity: 0, transform: `translate(${now.x}px, ${now.y + 26}px) rotate(${now.lean * 2}deg) scale(0.8)` }, { duration: prefersReducedMotion.current ? 0 : 240, easing: 'ease-in', fill: 'forwards' })
  fall.onfinish = () => (held.remove(), end())
}

/** A tag you just made goes from where you made it to its place among the others. Call it before it is there: it copies how `lamp` looks now. */
export function fly(lamp: HTMLElement, place: Place, end: () => void) {
  const from = lamp.getBoundingClientRect()
  down(lift(lamp, from), from, { x: 0, y: 0, lean: 0, size: 1 }, place, end, (far) => Math.min(460, 300 + far * 0.5), cubicInOut, 16)
}

/**
 * Lifts a tag. It hangs a little behind the pointer and leans into the way it goes. A press without a move stays a click.
 * Its place is kept open while it is in the hand (`hollow` in Sticker), so it comes down where it stays and nothing moves after that.
 */
export function carry(
  event: PointerEvent,
  lamp: HTMLElement,
  on: {
    lift: () => void
    /** On every frame, so what is under it can scroll. */
    move: (x: number, y: number) => void
    /** Let go: to put it down here, or to give it back. `false` is that it goes nowhere. */
    drop: (put: boolean) => unknown
    /** The tag it becomes. */
    place: Place
    /** It lies there. */
    end: (put: boolean) => void
  },
) {
  if (event.button || event.pointerType === 'touch') return // a finger scrolls
  const from = lamp.getBoundingClientRect()
  let [px, py] = [event.clientX, event.clientY]
  const [x0, y0] = [px, py]
  let frame = 0
  let held: HTMLElement | undefined
  const now: Pose = { x: 0, y: 0, lean: 0, size: 1.06 }

  const run = () => {
    const pull = prefersReducedMotion.current ? 1 : 0.42
    const by = (px - x0 - now.x) * pull
    now.x += by
    now.y += (py - y0 - now.y) * pull
    now.lean += ((prefersReducedMotion.current ? 0 : Math.max(-14, Math.min(14, by * 1.2))) - now.lean) * 0.18
    pose(held!, now)
    on.move(px, py)
    frame = requestAnimationFrame(run)
  }
  const go = (e: PointerEvent) => {
    ;[px, py] = [e.clientX, e.clientY]
    if (held || Math.hypot(px - x0, py - y0) < 5) return
    held = lift(lamp, from)
    play.tap()
    on.lift()
    run()
  }
  const end = (e: Event) => {
    stop()
    if (!held) return
    cancelAnimationFrame(frame)
    // The press was to carry it, not for the button under it.
    const deaf = (e: Event) => (e.preventDefault(), e.stopPropagation())
    window.addEventListener('click', deaf, true)
    setTimeout(() => window.removeEventListener('click', deaf, true), 40)
    const put = e.type === 'pointerup'
    if (on.drop(put) === false) gone(held, now, () => on.end(put))
    else down(held, from, now, on.place, () => on.end(put))
  }
  const quit = (e: KeyboardEvent) => {
    if (e.key !== 'Escape' || !held) return
    e.preventDefault()
    e.stopPropagation()
    end(e)
  }
  function stop() {
    window.removeEventListener('pointermove', go)
    window.removeEventListener('pointerup', end)
    window.removeEventListener('pointercancel', end)
    window.removeEventListener('keydown', quit, true)
  }
  window.addEventListener('pointermove', go)
  window.addEventListener('pointerup', end)
  window.addEventListener('pointercancel', end)
  window.addEventListener('keydown', quit, true)
}
