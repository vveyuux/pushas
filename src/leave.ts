import { cubicInOut, cubicOut } from 'svelte/easing'
import { prefersReducedMotion } from 'svelte/motion'

/** For what makes room or gives it back, with `transition:slide`. In many small steps, so nothing beside it jumps. */
export const smooth = { get duration() { return prefersReducedMotion.current ? 0 : 220 }, easing: cubicInOut }

/** Dialogs go the way they came, just quicker. Use as `out:leave|global`. */
export function leave(node: HTMLElement) {
  node.inert = true
  node.dataset.leaving = '' // fades the backdrop, which a transition can't reach
  const shrink = prefersReducedMotion.current ? 0 : 0.05
  return { duration: 190, easing: cubicOut, css: (t: number) => `opacity: ${t}; transform: scale(${1 - shrink + shrink * t})` }
}
