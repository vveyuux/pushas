// The ring around whatever has the focus is never cut off, and always has the color of the theme.
const shown = (e) => e.checkVisibility({ visibilityProperty: true, opacityProperty: true }) && !e.closest('[inert]') && !e.disabled
for (const sheet of document.styleSheets) {
  let all
  try {
    all = [...sheet.cssRules]
  } catch {
    continue
  }
  for (const r of all)
    if (r.selectorText?.includes(':focus-visible')) sheet.insertRule(r.cssText.replaceAll(':focus-visible', '[data-ring]'), sheet.cssRules.length)
}
const rings = async (name, root) => {
  const bad = new Map(),
    all = [...root.querySelectorAll('button,input,textarea,select,a[href],[tabindex="0"]')].filter(shown)
  let seen = 0
  document.dispatchEvent(new KeyboardEvent('keydown', { key: 'Tab', bubbles: true }))
  for (const e of all) {
    e.focus()
    e.dataset.ring = ''
    await new Promise(requestAnimationFrame)
    let r = e
    while (r && r !== root.parentElement) {
      const s = getComputedStyle(r)
      if (s.outlineStyle !== 'none' && parseFloat(s.outlineWidth) > 0) break
      r = r.parentElement
    }
    if (!r || r === root.parentElement || r === root) {
      const n = e.nextElementSibling
      if (n && getComputedStyle(n).outlineStyle !== 'none') r = n
      else {
        delete e.dataset.ring
        continue
      }
    }
    seen++
    const s = getComputedStyle(r),
      far = parseFloat(s.outlineWidth) + parseFloat(s.outlineOffset),
      b = r.getBoundingClientRect(),
      box = [b.left - far, b.top - far, b.right + far, b.bottom + far]
    const lamp = document.createElement('i')
    lamp.style.color = 'var(--lamp)'
    r.parentElement.append(lamp)
    if (getComputedStyle(lamp).color !== s.outlineColor) bad.set('another color ' + s.outlineColor, r.className || r.tagName)
    lamp.remove()
    for (let p = r.parentElement; p; p = p.parentElement) {
      const c = getComputedStyle(p)
      if (c.overflowX === 'visible' && c.overflowY === 'visible') {
        if (p === root) break
        continue
      }
      const q = p.getBoundingClientRect(),
        w = [q.left + p.clientLeft, q.top + p.clientTop, q.left + p.clientLeft + p.clientWidth, q.top + p.clientTop + p.clientHeight]
      const cut = [w[0] - box[0], w[1] - box[1], box[2] - w[2], box[3] - w[3]].map((x) => Math.round(x * 10) / 10)
      const scrolls = [p.scrollLeft > 1, p.scrollTop > 1, p.scrollLeft + p.clientWidth < p.scrollWidth - 1, p.scrollTop + p.clientHeight < p.scrollHeight - 1]
      // Further along in a list that scrolls it can lie half under the edge, that is no mistake.
      cut.forEach((x, i) => {
        if (x > 0.6 && !scrolls[i]) {
          const id = ((r.getAttribute('aria-label') || r.innerText || r.placeholder || r.querySelector?.('input')?.placeholder || r.className) + '')
              .replace(/svelte-\w+/g, '')
              .trim()
              .slice(0, 30),
            k = (p.className + '').replace(/svelte-\w+/g, '').trim() || p.tagName
          const key = k + ' cuts ' + 'left top right bottom'.split(' ')[i]
          if (!bad.has(key)) bad.set(key, id + ' ' + x)
        }
      })
      box[0] = Math.max(box[0], w[0])
      box[1] = Math.max(box[1], w[1])
      box[2] = Math.min(box[2], w[2])
      box[3] = Math.min(box[3], w[3])
      if (box[0] >= box[2] || box[1] >= box[3]) break
      if (p === root) break
    }
    delete e.dataset.ring
  }
  document.activeElement?.blur()
  ok(name + ' (' + seen + ' of ' + all.length + ')', !bad.size, [...bad].slice(0, 12))
}
await rings('main', $('.shell') ?? document.body)
await tour(rings)
