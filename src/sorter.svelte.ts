import { tick } from 'svelte'
import { prefersReducedMotion } from 'svelte/motion'
import { play } from './sound.svelte'

const LAND = 240 // as long as the cards take to their places, see `.moving` in App.svelte and RepoWindow.svelte

type Spot = { x: number; y: number; w: number; h: number }
/** `x` and `y` are one line, in which each has its own size. In a grid they go from place to place. */
type Places = { all: Spot[]; way: 'x' | 'y' | 'grid'; gap: number }

/** Cards, tabs or repos to drag into another order. The others make room, and `move` hears of it when the one in your hand has landed. */
export function sorter(
  move: (from: number, to: number) => void,
  {
    slots = (box) => [...box.querySelectorAll<HTMLElement>(':scope > .slot')],
    range = (_, count) => [0, count - 1],
    scroller = (box) => box,
  }: {
    slots?: (box: HTMLElement) => HTMLElement[]
    /** The first and the last place it can go to. */
    range?: (from: number, count: number) => [number, number]
    /** What scrolls, when that isn't the box itself. */
    scroller?: (box: HTMLElement) => HTMLElement
  } = {},
) {
  let drag = $state.raw<Places & { from: number; to: number; by: [number, number]; held: boolean }>()
  let stop: (() => void) | undefined
  let land: (() => void) | undefined // ends the way down at once

  function measure(box: HTMLElement): Places {
    const { display, flexDirection, gridTemplateColumns, columnGap, rowGap } = getComputedStyle(box)
    const way = display === 'grid' ? (gridTemplateColumns.includes(' ') ? 'grid' : 'y') : flexDirection === 'row' ? 'x' : 'y'
    const all = slots(box).map((e) => ({ x: e.offsetLeft, y: e.offsetTop, w: e.offsetWidth, h: e.offsetHeight }))
    return { all, way, gap: parseFloat(way === 'x' ? columnGap : rowGap) || 0 }
  }
  const start = ({ way }: Places, spot: Spot) => (way === 'x' ? spot.x : spot.y)
  const size = ({ way }: Places, spot: Spot) => (way === 'x' ? spot.w : spot.h)
  const along = ({ way }: Places, far: number): [number, number] => (way === 'x' ? [far, 0] : [0, far])

  function settle(places: Places, from: number, to: number) {
    const [mine, other] = [places.all[from], places.all[to]]
    const by = places.way === 'grid' ? ([other.x - mine.x, other.y - mine.y] as [number, number]) : along(places, start(places, other) - start(places, mine) + (to > from ? size(places, other) - size(places, mine) : 0))
    drag = { ...places, from, to, by, held: false }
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
    land?.()
    let places = measure(box)
    const [first, last] = range(from, places.all.length)
    if (last <= first) return
    const view = scroller(box)
    const down = { x: event.clientX, y: event.clientY, left: view.scrollLeft, top: view.scrollTop }
    let now = { x: down.x, y: down.y }
    let seen = `${down.left} ${down.top}`
    let frame = 0
    const place = () => {
      const { all, way } = places
      if (!drag && Math.hypot(now.x - down.x, now.y - down.y) < 5) return
      if (!drag) play.tap()
      const mine = all[from]
      const there = all.slice(first, last + 1)
      const keep = (far: number, at: 'x' | 'y', wide: 'w' | 'h') => Math.max(Math.min(...there.map((s) => s[at])) - mine[at], Math.min(Math.max(...there.map((s) => s[at] + s[wide])) - mine[at] - mine[wide], far))
      const x = way === 'y' ? 0 : keep(now.x - down.x + view.scrollLeft - down.left, 'x', 'w')
      const y = way === 'x' ? 0 : keep(now.y - down.y + view.scrollTop - down.top, 'y', 'h')
      let to = from
      if (way === 'grid') {
        const far = (s: Spot) => Math.hypot(s.x + s.w / 2 - mine.x - mine.w / 2 - x, s.y + s.h / 2 - mine.y - mine.h / 2 - y)
        for (let i = first; i <= last; i++) if (far(all[i]) < far(all[to])) to = i
      } else {
        const [at, long] = [start(places, mine) + x + y, size(places, mine)]
        const middle = (i: number) => start(places, all[i]) + size(places, all[i]) / 2
        while (to < last && at + long > middle(to + 1)) to++
        while (to > first && at < middle(to - 1)) to--
      }
      if (drag && to !== drag.to) play.tick(to % 11)
      drag = { ...places, from, to, by: [x, y], held: true }
    }
    // Near an edge the others come along.
    const run = () => {
      frame = requestAnimationFrame(run)
      if (!drag) return
      const edge = view.getBoundingClientRect()
      const flat = places.way === 'x'
      const [at, low, high] = flat ? [now.x, edge.left, edge.right] : [now.y, edge.top, edge.bottom]
      const pull = Math.min(0, at - low - 36) + Math.max(0, at - high + 36)
      if (pull) view.scrollBy(flat ? pull / 5 : 0, flat ? 0 : pull / 5)
      const scrolled = `${view.scrollLeft} ${view.scrollTop}`
      if (scrolled === seen) return
      seen = scrolled
      places = measure(box) // what comes into sight can be taller than it was out of it
      place()
    }
    const go = (e: PointerEvent) => ((now = { x: e.clientX, y: e.clientY }), place())
    const end = (e: Event) => {
      stop?.()
      if (!drag) return
      // The press was for the drag, not for the button under it.
      const deaf = (e: Event) => (e.preventDefault(), e.stopPropagation())
      window.addEventListener('click', deaf, true)
      setTimeout(() => window.removeEventListener('click', deaf, true), 40)
      settle(measure(box), from, e.type === 'pointerup' ? drag.to : from)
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
      const [first, last] = range(from, places.all.length)
      if (from + by < first || from + by > last) return
      play.tick((from + by) % 11)
      settle(places, from, from + by)
    },
    card: (i: number) => ({ up: drag?.from === i, held: drag?.from === i && drag.held }),
    off(i: number) {
      if (!drag) return
      const { from, to, by, all, way, gap } = drag
      const next = i > from && i <= to ? i - 1 : i < from && i >= to ? i + 1 : i
      const [x, y] = i === from ? by : way === 'grid' ? [all[next].x - all[i].x, all[next].y - all[i].y] : along(drag, (next - i) * (size(drag, all[from]) + gap))
      return `translate(${x}px, ${y}px)`
    },
  }
}
