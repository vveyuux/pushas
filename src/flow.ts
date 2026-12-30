type Place = { box: DOMRect; opacity: number }
export const GLIDE = 'cubic-bezier(0.5, 0, 0.15, 1)'
const flows = new WeakMap<Element, Animation>() // what still moves

/** Where the rows are right now, also those on their way. Ask before the list changes. */
export function places(list: HTMLElement) {
  const all = new Map<HTMLElement, Place>()
  for (const row of list.children as HTMLCollectionOf<HTMLElement>) {
    const box = row.getBoundingClientRect()
    if (box.height) all.set(row, { box, opacity: flows.has(row) ? +getComputedStyle(row).opacity : 1 })
  }
  return all
}

/**
 * The list has changed: what stays glides to its new place, what goes fades where it was, what comes rises when there is room.
 * Only what you see in `view` moves, so it is as quick with hundreds.
 */
export function flow(list: HTMLElement, view: DOMRect, was: Map<HTMLElement, Place>) {
  const seen = ({ top, bottom }: DOMRect) => bottom > view.top && top < view.bottom
  const move = (row: HTMLElement, look: Keyframe[], time: KeyframeAnimationOptions, end?: () => void) => {
    const motion = row.animate(look, { fill: 'backwards', ...time })
    flows.set(row, motion)
    motion.finished.then(() => {
      if (flows.get(row) !== motion) return
      flows.delete(row)
      end?.()
      motion.cancel() // or it holds on to how it ended
    }, () => {})
  }
  const rows = [...(list.children as HTMLCollectionOf<HTMLElement>)]
  for (const row of rows) if (flows.has(row)) flows.get(row)!.cancel(), flows.delete(row), stay(row)
  delete list.dataset.goes
  if (list.hidden) list.dataset.goes = '' // nothing is left of it, but that still has to fade
  const now = new Map(rows.map((row) => [row, row.getBoundingClientRect()]))
  const inner = list.getBoundingClientRect()
  let nth = 0
  for (const row of rows) {
    const from = was.get(row)
    const to = now.get(row)!
    if (!to.height) {
      if (!from || !seen(from.box)) continue
      row.dataset.goes = ''
      Object.assign(row.style, { left: `${from.box.left - inner.left}px`, top: `${from.box.top - inner.top}px`, width: `${from.box.width}px`, height: `${from.box.height}px` })
      move(row, [{ opacity: from.opacity }, { opacity: 0, transform: 'scale(0.98)' }], { duration: 130, easing: 'ease-out', fill: 'both' }, () => (stay(row), delete list.dataset.goes))
    } else if (!from) {
      if (seen(to)) move(row, [{ opacity: 0, transform: 'translateY(12px)' }, {}], { duration: 260, delay: 90 + 22 * Math.min(nth++, 10), easing: 'cubic-bezier(0.23, 1, 0.32, 1)' })
    } else if (seen(from.box) || seen(to)) {
      // One from far away comes in over the edge.
      const top = Math.max(view.top - to.height - 40, Math.min(view.bottom + 40, from.box.top))
      const [x, y] = [from.box.left - to.left, top - to.top]
      if (x || y || from.opacity < 1) move(row, [{ transform: `translate(${x}px, ${y}px)`, opacity: from.opacity }, {}], { duration: 300, easing: GLIDE })
    }
  }
}

/** It has no place of its own anymore. */
function stay(row: HTMLElement) {
  delete row.dataset.goes
  for (const side of ['left', 'top', 'width', 'height']) row.style.removeProperty(side)
}
