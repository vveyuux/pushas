/** Slides a group's marker, its first child, onto the option at `index`. */
export const follow = (index: number) => (group: HTMLElement) => {
  const watch = new ResizeObserver(() => {
    const { offsetLeft, offsetTop, offsetWidth, offsetHeight } = group.children[Math.max(0, index) + 1] as HTMLElement
    const marker = group.children[0] as HTMLElement
    marker.style.cssText = `width: ${offsetWidth}px; height: ${offsetHeight}px; transform: translate(${offsetLeft}px, ${offsetTop}px)`
  })
  watch.observe(group)
  return () => watch.disconnect()
}
