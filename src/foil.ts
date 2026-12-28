import { prefersReducedMotion } from 'svelte/motion'

const PACE = 80 // ms until most of the way to the mouse is done

/** The light on the foil in here goes after the mouse, and back when it leaves. It only moves layers that are drawn already, see Foil.svelte. */
export function foil(node: HTMLElement) {
  let [x, y, toX, toY] = [0.5, 0.5, 0.5, 0.5]
  let [frame, last] = [0, 0]
  const step = (now: number) => {
    const part = prefersReducedMotion.current ? 1 : 1 - Math.exp(-Math.min(50, now - last) / PACE)
    last = now
    x += (toX - x) * part
    y += (toY - y) * part
    const there = Math.abs(toX - x) + Math.abs(toY - y) < 0.002
    if (there) [x, y] = [toX, toY]
    node.style.setProperty('--foil-x', x.toFixed(4))
    node.style.setProperty('--foil-y', y.toFixed(4))
    frame = there ? 0 : requestAnimationFrame(step)
    if (there && !node.dataset.lit) delete node.dataset.shines
  }
  const go = (x: number, y: number) => {
    ;[toX, toY] = [x, y]
    if (frame) return
    node.dataset.shines = ''
    last = performance.now()
    frame = requestAnimationFrame(step)
  }
  let box: DOMRect | undefined // a scroll moves it, so not for longer than the mouse is here
  const move = (e: PointerEvent) => {
    if (e.pointerType === 'touch') return
    box ??= node.getBoundingClientRect()
    node.dataset.lit = 'on'
    const part = (at: number, size: number) => Math.max(0, Math.min(1, at / size))
    go(part(e.clientX - box.left, box.width), part(e.clientY - box.top, box.height))
  }
  const leave = () => {
    box = undefined
    delete node.dataset.lit
    go(0.5, 0.5)
  }
  const scrolled = () => (box = undefined)
  node.addEventListener('pointermove', move)
  node.addEventListener('pointerleave', leave)
  addEventListener('scroll', scrolled, true)
  return () => {
    cancelAnimationFrame(frame)
    node.removeEventListener('pointermove', move)
    node.removeEventListener('pointerleave', leave)
    removeEventListener('scroll', scrolled, true)
  }
}
