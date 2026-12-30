import { tick } from 'svelte'
import { prefersReducedMotion } from 'svelte/motion'
import { play } from './sound.svelte'

const LAND = 240 // as long as the cards take to their places, see `.moving` in App.svelte and RepoWindow.svelte

/** Cards or tabs in a row or a column to drag into another order. The others make room, and `move` hears of it when the card has landed. */
export function sorter(move: (from: number, to: number) => void) {
  let drag = $state.raw<{ from: number; to: number; by: number; room: number; held: boolean }>()
  let across = $state(false)
  let stop: (() => void) | undefined
  let land: (() => void) | undefined // ends the way down at once

  function measure(box: HTMLElement) {
    land?.()
    const style = getComputedStyle(box)
    across = style.flexDirection === 'row'
    const all = [...box.querySelectorAll<HTMLElement>(':scope > .slot')].map((e) => (across ? { at: e.offsetLeft, size: e.offsetWidth } : { at: e.offsetTop, size: e.offsetHeight }))
    return { all, gap: parseFloat(across ? style.columnGap : style.rowGap) || 0 }
  }
  type Places = ReturnType<typeof measure>

  function settle({ all, gap }: Places, from: number, to: number) {
    const by = to > from ? all[to].at + all[to].size - all[from].at - all[from].size : all[to].at - all[from].at
    drag = { from, to, by, room: all[from].size + gap, held: false }
    const timer = setTimeout(() => land?.(), prefersReducedMotion.current ? 0 : LAND)
    land = () => {
      clearTimeout(timer)
      land = drag = undefined
      if (to === from) return
      const focused = document.activeElement as HTMLElement | null
      move(from, to)
      tick().then(() => focused?.isConnected && focused !== document.activeElement && focused.focus({ preventScroll: true })) // one that moves in the page loses it
    }
  }

  function grab(event: PointerEvent, box: HTMLElement, from: number) {
    // A finger scrolls them.
    if (event.button || event.pointerType === 'touch' || stop || (event.target as Element).closest('.check, .seal, .button, .shut')) return
    const places = measure(box)
    const { all, gap } = places
    if (all.length < 2) return
    const last = all.length - 1
    const mine = all[from]
    const pointer = (e: PointerEvent) => (across ? e.clientX : e.clientY)
    const scrolled = () => (across ? box.scrollLeft : box.scrollTop)
    const middle = (i: number) => all[i].at + all[i].size / 2
    const [down, before] = [pointer(event), scrolled()]
    let now = down
    let frame = 0
    const place = () => {
      const far = now - down + scrolled() - before
      if (!drag && Math.abs(now - down) < 5) return
      if (!drag) play.tap()
      const by = Math.max(all[0].at - mine.at, Math.min(all[last].at + all[last].size - mine.at - mine.size, far))
      let to = from
      while (to < last && mine.at + mine.size + by > middle(to + 1)) to++
      while (to > 0 && mine.at + by < middle(to - 1)) to--
      if (drag && to !== drag.to) play.tick(to % 11)
      drag = { from, to, by, room: mine.size + gap, held: true }
    }
    // Near an edge the others come along.
    const run = () => {
      const edge = box.getBoundingClientRect()
      const pull = Math.min(0, now - (across ? edge.left : edge.top) - 36) + Math.max(0, now - (across ? edge.right : edge.bottom) + 36)
      if (drag && pull) box.scrollBy(across ? pull / 5 : 0, across ? 0 : pull / 5), place()
      frame = requestAnimationFrame(run)
    }
    const go = (e: PointerEvent) => ((now = pointer(e)), place())
    const end = (e: Event) => {
      stop?.()
      if (!drag) return
      // The press was for the drag, not for the button under it.
      const deaf = (e: Event) => (e.preventDefault(), e.stopPropagation())
      window.addEventListener('click', deaf, true)
      setTimeout(() => window.removeEventListener('click', deaf, true), 40)
      settle(places, from, e.type === 'pointerup' ? drag.to : from)
    }
    const quit = (e: KeyboardEvent) => {
      if (e.key !== 'Escape' || !drag) return
      e.preventDefault()
      e.stopPropagation()
      end(e)
    }
    stop = () => {
      cancelAnimationFrame(frame)
      window.removeEventListener('pointermove', go)
      window.removeEventListener('pointerup', end)
      window.removeEventListener('pointercancel', end)
      window.removeEventListener('keydown', quit, true)
      stop = undefined
    }
    window.addEventListener('pointermove', go)
    window.addEventListener('pointerup', end)
    window.addEventListener('pointercancel', end)
    window.addEventListener('keydown', quit, true)
    frame = requestAnimationFrame(run)
  }

  return {
    get moving() {
      return !!drag
    },
    grab,
    /** With the keyboard: Alt and an arrow. */
    key(event: KeyboardEvent, box: HTMLElement, from: number) {
      const by = { ArrowUp: -1, ArrowLeft: -1, ArrowDown: 1, ArrowRight: 1 }[event.key]
      if (!by || !event.altKey || stop) return
      event.preventDefault()
      if (land) return // one at a time
      const places = measure(box)
      if (!places.all[from + by]) return
      play.tick((from + by) % 11)
      settle(places, from, from + by)
    },
    card: (i: number) => ({ up: drag?.from === i, held: drag?.from === i && drag.held }),
    off(i: number) {
      if (!drag) return
      const { from, to, by, room } = drag
      const far = i === from ? by : i > from && i <= to ? -room : i < from && i >= to ? room : 0
      return across ? `translateX(${far}px)` : `translateY(${far}px)`
    },
  }
}
