import { cubicInOut, cubicOut, quadInOut } from 'svelte/easing'
import { prefersReducedMotion } from 'svelte/motion'

/** For what makes room or gives it back, with `transition:slide`. In many small steps, so nothing beside it jumps. */
export const smooth = { get duration() { return prefersReducedMotion.current ? 0 : 220 }, easing: cubicInOut }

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

/** Opens a dialog. Use as `{@attach show}`. */
export function show(node: HTMLDialogElement) {
  node.showModal()
  hold(node)
}

/** Dialogs go the way they came, just quicker. It begins slowly, so a late first frame takes nothing away. Use as `out:leave|global`. */
export function leave(node: HTMLElement) {
  node.inert = true
  node.dataset.leaving = '' // fades the backdrop, which a transition can't reach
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
