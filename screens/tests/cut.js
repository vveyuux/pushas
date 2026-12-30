// No word is cut off, but for names and paths.
const own =
  '.chosen span:not(.bad),.path,.name,.repo,.where,.remote,h2,.title,.ref,.row .subject,.file,code,.line,.last,.owner,.pick,figcaption,.info,.text .path,.tidy .card,[title*="/"]'
const whole = async (name, root) => {
  const bad = new Set()
  for (const e of root.querySelectorAll('*')) {
    if (!e.checkVisibility({ visibilityProperty: true, opacityProperty: true }) || e.closest('svg,[inert],' + own) || /very long name/.test(e.textContent)) continue
    const s = getComputedStyle(e)
    if (s.textOverflow !== 'ellipsis' && s.whiteSpace !== 'nowrap') continue
    if (s.overflowX === 'visible' || !e.innerText?.trim()) continue
    if (e.scrollWidth > e.clientWidth + 1 && !/auto|scroll/.test(s.overflowX))
      bad.add(e.innerText.trim().slice(0, 40) + ' <' + e.className.replace?.(/svelte-\w+/g, '').trim() + '> ' + e.scrollWidth + '>' + e.clientWidth)
  }
  ok(name, !bad.size, [...bad].slice(0, 8))
  if (name !== 'a question')
    for (const b of [...root.querySelectorAll('.trigger')].filter(
      (e) => !e.disabled && e.checkVisibility({ visibilityProperty: true }) && !e.closest('[inert]'),
    )) {
      b.click()
      await new Promise((r) => setTimeout(r, 40))
      const l = document.querySelector('[popover]:not(dialog):popover-open')
      if (l) {
        const cut = [...l.querySelectorAll('.label')].filter((e) => e.scrollWidth > e.clientWidth)
        if (cut.length) bad.add('menu ' + b.getAttribute('aria-label') + ': ' + cut.map((e) => e.innerText + ' ' + e.scrollWidth + '>' + e.clientWidth))
        const r = l.getBoundingClientRect()
        if (r.right > innerWidth || r.left < 0) bad.add('out of the window ' + b.getAttribute('aria-label'))
      }
      b.click()
      await new Promise((r) => setTimeout(r, 230))
    }
  ok(name + ' menus', !bad.size, [...bad].slice(0, 8))
}
await whole('main', $('.shell') ?? document.body)
await tour(whole)
