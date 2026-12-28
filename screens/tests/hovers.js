// What lies under the pointer stays there when it lifts, and a press never slips off.
let swapped = 0
for (const sheet of document.styleSheets) {
  let all
  try {
    all = [...sheet.cssRules]
  } catch {
    continue
  }
  all.forEach((r, i) => {
    const c = r.cssText
    if (!/:hover|:active/.test(c)) return
    const to = c
      .replace(/:hover(?![\w-]|\s*:\s)/g, ':is(:hover,[data-hover])')
      .replace(/:active(?![\w-])/g, ':is(:active,[data-press])')
      .replace(/\((:is\(:hover,\[data-hover\]\)): hover\)/g, '(hover: hover)')
    try {
      sheet.insertRule(to, i)
      sheet.deleteRule(i + 1)
      swapped++
    } catch (e) {
      out.push('FAIL rule ' + c.slice(0, 90))
    }
  })
}
ok('hover rules ' + swapped, swapped > 60)
const still = document.createElement('style')
still.textContent = '*,*::before,*::after{transition:none!important}.item{content-visibility:visible!important}'
const nameOf = (e) =>
  e
    ? (
        (e.getAttribute('aria-label') || e.innerText || e.placeholder || '') +
        ' <' +
        e.tagName.toLowerCase() +
        '.' +
        (e.getAttribute('class') ?? '')
          .replace(/svelte-\w+/g, '')
          .trim()
          .replace(/\s+/g, '.') +
        '>'
      )
        .trim()
        .replace(/\n/g, ' ')
        .slice(0, 70)
    : 'nothing'
const set = (e, k) => {
    for (let p = e; p; p = p.parentElement) p.setAttribute(k, '')
  },
  unset = (e, k) => {
    for (let p = e; p; p = p.parentElement) p.removeAttribute(k)
  }
const hovers = async (name, root) => {
  document.head.append(still)
  const bad = new Map()
  let seen = 0,
    slips = 0
  for (const e of root.querySelectorAll('button,a[href],label,input:not([type=radio],[type=checkbox]),textarea,[role=option],[role=slider],[role=switch]')) {
    if (e.disabled || e.closest('[inert]') || (e.matches('label') && !e.querySelector('input'))) continue
    let c = [0, 0, innerWidth, innerHeight]
    for (let p = e.parentElement; p; p = p.parentElement) {
      const s = getComputedStyle(p)
      if (s.overflowX === 'visible' && s.overflowY === 'visible') continue
      const q = p.getBoundingClientRect()
      c = [
        Math.max(c[0], q.left + p.clientLeft),
        Math.max(c[1], q.top + p.clientTop),
        Math.min(c[2], q.left + p.clientLeft + p.clientWidth),
        Math.min(c[3], q.top + p.clientTop + p.clientHeight),
      ]
    }
    const b = e.getBoundingClientRect(),
      w = b.width,
      h = b.height
    if (!w || !h) continue
    const pts = [],
      L = Math.ceil(b.left),
      R = Math.floor(b.right) - 1,
      U = Math.ceil(b.top),
      B = Math.floor(b.bottom) - 1
    for (const y of [0, 0.25, 0.5, 0.75, 1])
      for (const x of [0, 0.25, 0.5, 0.75, 1]) {
        const X = Math.round(L + (R - L) * x),
          Y = Math.round(U + (B - U) * y)
        if (X > c[0] && X < c[2] && Y > c[1] && Y < c[3]) pts.push([X, Y, x === 0.5 && y === 0.5])
      }
    if (!pts.length) continue
    const on = ([x, y]) => {
      const t = document.elementFromPoint(x, y)
      return !!t && (e.contains(t) || t.closest('label')?.contains(e))
    }
    const none = pts.map(on)
    set(e.parentElement, 'data-hover')
    const near = pts.map(on)
    set(e, 'data-hover')
    if (!e.checkVisibility({ visibilityProperty: true, opacityProperty: true })) {
      unset(e, 'data-hover')
      continue
    }
    seen++
    const over = pts.map(on),
      mid = pts.findIndex((p) => p[2])
    const say = (what, i) => {
      const t = document.elementFromPoint(pts[i][0], pts[i][1])
      const k = what + ' ' + (e.getAttribute('class') ?? e.tagName).replace(/svelte-\w+/g, '').trim()
      if (!bad.has(k))
        bad.set(
          k,
          nameOf(e) +
            ' at ' +
            Math.round((pts[i][0] - b.left) * 10) / 10 +
            ',' +
            Math.round((pts[i][1] - b.top) * 10) / 10 +
            ' of ' +
            Math.round(w) +
            'x' +
            Math.round(h) +
            ' is ' +
            nameOf(t),
        )
    }
    const above = mid >= 0 && !over[mid] && document.elementFromPoint(pts[mid][0], pts[mid][1])?.closest('.peek,.drawer,.refs,.sheet')
    if (mid >= 0 && !over[mid] && !(above && !above.contains(e))) say('COVERED', mid)
    const lost = pts.findIndex((_, i) => (none[i] || near[i]) && !over[i])
    if (lost >= 0) say('HOVER GOES', lost)
    set(e, 'data-press')
    const down = pts.map(on)
    const slip = pts.findIndex((_, i) => over[i] && !down[i])
    if (slip >= 0 && e.matches('button,label')) {
      slips++
      const [clientX, clientY] = pts[slip],
        at = { bubbles: true, clientX, clientY, button: 0 }
      unset(e, 'data-press')
      ;(document.elementFromPoint(clientX, clientY) ?? e).dispatchEvent(new PointerEvent('pointerdown', at))
      set(e, 'data-press')
      let got = 0
      const catcher = (ev) => {
        got += e.contains(ev.target)
        ev.preventDefault()
        ev.stopImmediatePropagation()
      }
      addEventListener('click', catcher, true)
      document.elementFromPoint(clientX, clientY)?.dispatchEvent(new PointerEvent('pointerup', at))
      removeEventListener('click', catcher, true)
      if (got !== 1) say('PRESS SLIPS ' + got, slip)
    }
    unset(e, 'data-press')
    unset(e, 'data-hover')
  }
  still.remove()
  ok(name + ' (' + seen + ', ' + slips + ' slip)', !bad.size, [...bad])
}

for (let i = 0; i < 3; i++) {
  const s = $$('header input[type=radio]')[i]
  if (!s) break
  s.click()
  await z(700)
  await hovers(
    'main ' +
      $('.list ul')
        .className.replace(/svelte-\w+/g, '')
        .trim(),
    $('.shell') ?? document.body,
  )
}
$('header input[type=radio]')?.click()
await z(500)
await tour(hovers)
