// What every check can use. The page is ready when this runs.
const z = (ms) => new Promise((r) => setTimeout(r, ms)),
  out = [],
  ok = (n, v, x = '') => out.push((v ? 'ok ' : 'FAIL ') + n + ' ' + (v ? '' : JSON.stringify(x))),
  $ = (s) => document.querySelector(s),
  $$ = (s) => [...document.querySelectorAll(s)],
  D = () => $$('dialog[open]:not([data-leaving])').at(-1),
  F = __F,
  // Nothing hears a press while a window goes, and on a busy computer that takes a while.
  gone = async () => {
    for (let i = 0; i < 40 && $('dialog[data-leaving]'); i++) await z(50)
  }
const vis = (l) => l.filter((e) => e.offsetParent),
  type = (e, v) => {
    e.value = v
    e.dispatchEvent(new Event('input', { bubbles: true }))
  },
  send = async (ms = 900) => {
    D().querySelector('form').requestSubmit()
    await z(ms)
  },
  close = async () => {
    D().dispatchEvent(new Event('cancel', { cancelable: true }))
    await z(420)
    await gone()
  }
const dock = async (i) => {
  $('nav .plus').closest('button').click()
  await z(350)
  vis($$('[role=option]'))[i].click()
  await z(900)
}
const acc = async (i) => {
  D().querySelector('button .tag').closest('button').click()
  await z(350)
  vis($$('[role=option]'))
    .find((e) => e.innerText.includes(i))
    .click()
  await z(250)
}
const seg = async (i) => {
  vis([...D().querySelectorAll('.from input, .from [role=radio], .from button')])[i].click()
  await z(500)
}
const row = (n) => $$('.list .item').find((e) => e.querySelector('strong').textContent.trim() === n),
  more = (n) => [...row(n).querySelectorAll('.more')].filter((e) => e.offsetParent),
  keep = () => {}
const C = '/Users/ann/code/',
  main = () => D().querySelector('.main'),
  num = () => main().innerText.match(/\d+/)?.[0],
  last = (c) => F.calls.filter((x) => x[0] === c).at(-1)?.[1],
  count = (c) => F.calls.filter((x) => x[0] === c).length,
  toasts = () =>
    $$('.toast')
      .filter((e) => !/kind|update/.test(e.className))
      .map((e) => e.innerText.replace(/\s+/g, ' ').trim())
      .filter((t, i, all) => all.indexOf(t) === i),
  clear = async () => {
    $$('.toast .close').forEach((b) => b.click())
    await z(300)
  },
  back = async (ms = 500) => {
    window.dispatchEvent(new Event('focus'))
    await z(ms)
  }
const fits = (n) => {
  const d = D(),
    r = d.getBoundingClientRect(),
    wide = [...d.querySelectorAll('*')]
      .filter((e) => e.offsetParent && !e.closest('.screen,.grid,nav,svg,input') && e.getBoundingClientRect().right > r.right + 1)
      .map((e) => e.className + ' ' + e.innerText?.slice(0, 30))
  ok(n + ' fits', d.scrollWidth <= d.clientWidth + 1 && r.top >= 0 && r.bottom <= innerHeight + 1 && !wide.length, [
    d.scrollWidth,
    d.clientWidth,
    r.top,
    r.bottom,
    innerHeight,
    wide,
  ])
}
localStorage.setItem('sound', 'off')

const W = __W,
  file = (n) => [...D().querySelectorAll('.file')].find((e) => e.title.includes(n)),
  openRepo = async (n, i = 0) => {
    const r = row(n)
    ;(i ? r.querySelector('button.graph') : r.querySelector('button.open')).click()
    await z(900)
  }

Object.defineProperty(navigator, 'clipboard', {
  value: {
    writeText: async (t) => {
      F.copied = t
    },
  },
  configurable: true,
})
// The change of a file in the history: beside the files, or over all of it in a small window.
const code = () => D().querySelector('.deck .code') ?? D().querySelector('.peek.peeking')
const acted = () => W.acts.at(-1),
  acts = (n) => W.acts.filter((a) => a.act === n).length,
  by = (l, at = D()) => [...at.querySelectorAll('button')].find((b) => (b.getAttribute('aria-label') ?? '').startsWith(l)),
  // A window has its own copy of the messages, and what is behind it can't be pressed.
  act = () => (D() ?? document).querySelector('.toast .text .button') ?? $('.toast .text .button'),
  press = async (e, ms = 350) => {
    e.click()
    await z(ms)
  },
  hold = async (o, ms = 250) => {
    document.activeElement.dispatchEvent(new KeyboardEvent('keydown', { bubbles: true, cancelable: true, ...o }))
    await z(ms)
  },
  ref = (n) =>
    [...D().querySelectorAll('.refs li')].find((l) => l.querySelector('.ref')?.title.split('\n')[0] === n || l.querySelector('.ref')?.innerText.trim() === n),
  menu = async (t, i) => {
    t.click()
    await z(350)
    const o = [...$$('[popover]:not(dialog):popover-open [role=option]')],
      x = typeof i === 'number' ? o.at(i) : o.find((e) => e.innerText.trim().startsWith(i))
    if (!x) throw Error('no choice ' + i + ' in ' + o.map((e) => e.innerText.trim()))
    x.click()
    await z(500)
  },
  lab = () => [...D().querySelectorAll('.file')].sort((a, b) => a.id.slice(5) - b.id.slice(5)).map((e) => e.querySelector('strong').innerText),
  go = () => D().querySelector('.go'),
  subj = () => D().querySelector('input.field:not([type=search])'),
  shut = async () => {
    const c = D().querySelector('.changes.narrow.open .right :is(.close,.back)')
    if (c) await press(c, 450)
  },
  fit = (n) => {
    const d = D(),
      box = d.getBoundingClientRect(),
      wide = [...d.querySelectorAll('*')]
        .filter(
          (e) =>
            e.offsetParent &&
            getComputedStyle(e).visibility === 'visible' &&
            !e.closest('.screen,.options,.all,svg') &&
            e.getBoundingClientRect().right > box.right + 1,
        )
        .map((e) => e.className + ' ' + e.innerText?.slice(0, 30))
    ok(n + ' fits', d.scrollWidth <= d.clientWidth + 1 && box.top >= 0 && box.bottom <= innerHeight + 1 && !wide.length, [
      d.scrollWidth,
      d.clientWidth,
      box.top,
      box.bottom,
      innerHeight,
      wide,
    ])
    const bad = [...D().querySelectorAll('.keys,.bar,.row,footer,header')].filter(
      (e) => e.offsetParent && e.scrollWidth > e.clientWidth + 1 && !e.closest('.view'),
    )
    ok(
      n + ' no row too wide',
      !bad.length,
      bad.map((e) => e.className + ' ' + e.scrollWidth + '>' + e.clientWidth),
    )
  }

// What `see` gives in every frame after `run`, to check what happens on the way and not only the end.
const film = async (run, ms, see) => {
  const all = [],
    end = performance.now() + ms
  run()
  while (performance.now() < end) {
    await new Promise(requestAnimationFrame)
    all.push(see())
  }
  return all
}
// It was somewhere on the way too. How often depends on how busy the computer is.
const between = (all) => all.some((x) => x > Math.min(all[0] ?? 0, all.at(-1) ?? 0) && x < Math.max(all[0] ?? 0, all.at(-1) ?? 0))
const steps = (all) => new Set(all.filter((x) => x !== undefined)).size

const pal = () => $('dialog[open]:not([data-leaving]) [role=combobox][aria-controls]:not(.trigger)')?.closest('dialog'),
  cmdk = async (o = { key: 'k' }) => {
    document.activeElement.dispatchEvent(new KeyboardEvent('keydown', { bubbles: true, cancelable: true, metaKey: true, ...o }))
    await z(400)
  }

// The words on the buttons, in the language of this run.
const T0 = (() => {
  const say = (w) => __th?.[w] ?? w
  return Object.fromEntries(
    Object.entries({
      shim: 'PushAs in the terminal',
      move: 'Accounts on another computer',
      show: 'Show the folder',
      places: 'Where you were',
      terminal: 'Open in the terminal',
      takein: 'Take in a patch…',
      aspatch: 'Save as a patch…',
      worked: 'Bisect: find what broke it after this',
      compare: 'Compare with {name}',
      two: 'Compare the two',
      swap: 'The other way around',
      getback: 'Get this version back',
      findcode: 'Find when this came into the code, or went',
      all: 'Show everything again',
      folder: 'Show by folder',
      onelist: 'Show as one list',
      wrote: 'Who wrote each line',
      beforeit: 'See the file before this change',
      showit: 'Show this commit',
      newer: 'Back to the newer version',
      commitpush: 'Commit and push',
      fetch: 'Fetch',
      push: 'Push',
      tidy: 'Tidy up commits',
      here: 'New branch here',
      does: ['Switch to this commit', 'Cherry-pick', 'Revert', 'Reset to here…'],
    }).map(([k, w]) => [k, Array.isArray(w) ? w.map(say) : say(w)]),
  )
})()

const esc = async () => {
  D().dispatchEvent(new Event('cancel', { cancelable: true }))
  await z(500)
  await gone()
}
// Goes through every window of the app, and calls `look` in each.
const tour = async (look) => {
  await openRepo('billing-api')
  await z(300)
  await look('changes', D())
  if (D().querySelector('.narrow')) {
    file('App.svelte').click()
    await z(500)
    await look('a change', D())
    D().querySelector('.right .close')?.click()
    await z(400)
  }
  const b = D().querySelector('.bar .branch')
  if (!b.disabled) {
    b.click()
    await z(400)
    await look('branches', D())
    b.click()
    await z(400)
  }
  D().querySelectorAll('.bar input')[1].click()
  await z(1400)
  await look('history', D())
  D().querySelectorAll('.list .row')[2].click()
  await z(700)
  await look('a commit', D())
  D().querySelector('.history .sheet ul button')?.click()
  await z(700)
  await look('a file of a commit', D())
  D().querySelector('.peek .close')?.click()
  await z(400)
  D().querySelectorAll('.bar input')[0].click()
  await z(500)
  if (!b.disabled) {
    b.click()
    await z(400)
  }
  ;[...D().querySelectorAll('.refs li')]
    .find((l) => l.textContent.includes('Try the new font'))
    .querySelector('.ref')
    .click()
  await z(700)
  await look('a stash', D())
  if (!b.disabled) {
    b.click()
    await z(400)
  }
  D().querySelector('.refs .head .add').click()
  await z(600)
  await look('new branch', D())
  await close()
  W.clashes = true
  W.work.staged = []
  W.work.changed = []
  await __TAURI_INTERNALS__.invoke('act', { act: { act: 'merge' } })
  await z(2100)
  file('pay.ts')?.click()
  await z(500)
  await look('a conflict', D())
  while (D()) {
    D().dispatchEvent(new Event('cancel', { cancelable: true }))
    await z(450)
  }
  for (const n of ['auto', 'appearance', 'storage', 'editor', 'shim', 'move', 'keys', 'help', 'changes', 'report']) {
    ok('a choice for ' + n, await __menu(n))
    await z(900)
    ok(n + ' opens', !!D())
    if (D()) {
      await look(n, D())
      await esc()
    }
  }
  await cmdk()
  await look('find a command', pal())
  await esc()
  for (const i of [0, 1]) {
    await dock(i)
    if (D()) {
      await look('dock ' + i, D())
      D().dispatchEvent(new Event('cancel', { cancelable: true }))
      await z(500)
    }
  }
  __byHand = true
  const asks = F.asked.length
  await openRepo('billing-api')
  await menu(D().querySelector('.refs [aria-label*=origin].trigger') ?? D().querySelectorAll('.refs .head .trigger')[0], 3)
  await z(700)
  await look('a question', D())
  ok('no taller than it has to be', D().offsetHeight < 260, D().offsetHeight)
  ok('it is the one of the app', D().matches('.ask') && F.asked.length === asks, [F.asked.length, asks])
  D().dispatchEvent(new Event('cancel', { cancelable: true }))
  await z(500)
  ok('and Escape is no', !D().matches('.ask'))
  await close()
  __byHand = false
  $('.person').click()
  await z(900)
  await look('account', D())
  await close()
  const c0 = $('aside article')
  if (c0) {
    if (!c0.querySelector('.more')) {
      c0.querySelector('.pick').click()
      await z(700)
    }
    ;[...c0.querySelectorAll('.more .button')].at(-2).click()
    await z(700)
    await look('signature', D())
    D().querySelector('.toggle').click()
    await z(2300)
    await look('signature on', D())
    await close()
  }
  await openRepo('billing-api')
  await press(D().querySelectorAll('.bar input')[1], 1400)
  await press(by(T0.tidy), 900)
  await look('tidy up', D())
  while (D()) await esc()
}
