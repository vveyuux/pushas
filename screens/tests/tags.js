// Your own tags: put on one repo or on many, and one press shows only those.
const strips = () => $$('.shelf .line .sticker'),
  strip = (n) => strips().find((e) => e.querySelector('span').textContent.trim() === n),
  shelf = () => strips().map((e) => [...e.querySelectorAll('span, small')].map((s) => s.textContent.trim()).join(' ') + (e.matches('.lit') ? '*' : '')).join(),
  listed = () => $$('.list .item').filter((e) => !e.hidden).map((e) => e.querySelector('strong').textContent.trim()).join(),
  on = (n) => [...row(n).querySelectorAll('.marks .sticker > span')].map((e) => e.textContent.trim()).join(),
  set = () => __calls.filter((c) => c[0] === 'set_tags').at(-1)?.[1].tags,
  none = __th?.['No tag'] ?? 'No tag',
  every = listed(),
  glass = (e) => e.style.getPropertyValue('--color'),
  // The bulb behind it, from 0 to 1.
  burns = (e) => +getComputedStyle(e, '::after').opacity
ok('all tags are over the list, with how many have them', shelf() === `client 3,backend 2,${none} 6`, shelf())
ok('each in its color, there and on the repos', glass(strip('client')) === __tags.colors.client && glass(row('checkout-web').querySelector('.marks .sticker')) === __tags.colors.client, glass(strip('client')))
ok('and none burns', $$('.sticker').every((e) => burns(e) === 0))
ok('and on their repos', on('billing-api') === 'backend,client' && on('design-tokens') === '', on('billing-api'))
const inside = (n) => {
  const bad = $$('.shelf .sticker, .shelf .key, .item:not([hidden]) .sticker').filter((e) => [...e.querySelectorAll('span')].some((s) => s.scrollWidth > s.clientWidth + 1) || e.getBoundingClientRect().right > Math.min(innerWidth, e.closest('.item, .shelf').getBoundingClientRect().right))
  ok(n, !bad.length, bad.map((e) => [e.textContent, e.scrollWidth, e.clientWidth, e.getBoundingClientRect().right]))
}
inside('they fit')

// One press shows a group. Nothing moves in the shelf.
const at = () => strips().map((e) => Math.round(e.getBoundingClientRect().left)).join()
{
  const was = at(),
    seen = await film(() => strip('client').click(), 400, at)
  ok('one press shows only those', listed() === 'billing-api,checkout-web,landing-page' && /client 3\*/.test(shelf()), [listed(), shelf()])
  ok('its bulb burns, there and on the repos, and no other', $$('.sticker').filter((e) => e.checkVisibility()).every((e) => burns(e) === +(e.querySelector('span').textContent === 'client')))
  ok('and the tags stay where they are', seen.every((x) => x === was), [was, seen.at(-1)])
}
await press(strip('backend'), 300)
ok('another one takes its place', listed() === 'billing-api,search-worker', listed())
await press(strip(none), 300)
ok('those without a tag', listed().split(',').length === 6 && !listed().includes('billing-api'), listed())
await press(strip(none), 300)
ok('once more and all are back', listed() === every && !/\*/.test(shelf()), shelf())
await press(row('checkout-web').querySelector('.marks .sticker'), 300)
ok('one on a repo does the same, and doesn’t open it', listed() === 'billing-api,checkout-web,landing-page' && !D(), [listed(), D()?.innerText.slice(0, 90)])
type($('header .field'), 'land')
await z(200)
ok('with a word too', listed() === 'landing-page', listed())
type($('header .field'), 'nothing')
await z(200)
ok('says what it looked for', /client \+ nothing/.test($('.blank h2').innerText), $('.blank')?.innerText)
await press($('.blank .button'), 300)
ok('and clears both', listed() === every && !$('header .field').value, listed())
type($('header .field'), 'backend')
await z(200)
ok('typing a tag finds its repos', listed() === 'billing-api,search-worker', listed())
type($('header .field'), '')
await z(200)

// The tags of one repo.
row('design-tokens').querySelector('.stick').click()
await z(600)
const names = (e) => [...e.querySelectorAll('.peg:not([inert]) .sticker > span')].map((e) => e.textContent).join(),
  up = () => names(D().querySelector('.panel')),
  down = () => names(D().querySelector('.tray')),
  peg = (n, at = D()) => [...at.querySelectorAll('.peg')].find((e) => e.querySelector('.sticker > span').textContent === n),
  middle = (e) => ((r) => [r.left + r.width / 2, r.top + r.height / 2])(e.getBoundingClientRect())
ok('all of yours wait under the screen', up() === '' && down() === 'client,backend' && document.activeElement === D().querySelector('input'), [up(), down()])
fit('the tags of a repo')
{
  // It flies from the tray to the screen, and nothing flashes there.
  const bars = [],
    box = D().querySelector('.on'),
    seen = await film(() => peg('backend').querySelector('button').click(), 600, () => (bars.push(box.matches('.long')), ((e) => e && Math.round(e.getBoundingClientRect().top))(D().querySelector('.panel .peg'))))
  ok('and no bar comes up beside them', !bars.some(Boolean), bars)
  ok('one flies up and burns', between(seen.filter((y) => y !== undefined)) && up() === 'backend' && down() === 'client' && burns(D().querySelector('.panel .sticker')) === 1, [up(), down(), seen])
}
ok('at once', set()[C + 'design-tokens'].join() === 'backend' && on('design-tokens') === 'backend', set())
const enter = async (ms = 500) => {
  D().querySelector('input').dispatchEvent(new KeyboardEvent('keydown', { key: 'Enter', bubbles: true, cancelable: true }))
  await z(ms)
}
type(D().querySelector('input'), ' BACKEND ')
await enter()
ok('no second one with other capitals', up() === 'backend', up())
type(D().querySelector('input'), 'cli')
await enter()
ok('Enter takes the one it found', up() === 'backend,client' && !D().querySelector('input').value, up())
type(D().querySelector('input'), 'design system')
await z(500)
const swatches = () => [...D().querySelectorAll('.swatch input')],
  shade = async (key, all = () => innerHeight) => {
    await press(D().querySelector('.tune'), 600)
    const dial = D().querySelector('.knob [role=slider]')
    dial.dispatchEvent(new KeyboardEvent('keydown', { key, bubbles: true, cancelable: true }))
    await z(200)
    const box = D().querySelector('.knob').getBoundingClientRect(),
      face = D().querySelector('.knob .face').getBoundingClientRect()
    ok('nothing cuts off the knob', box.left >= 0 && box.right <= innerWidth && box.bottom <= all() && !!document.elementFromPoint(face.left + 100, face.bottom - 4)?.closest('.knob'), box)
    await press(D().querySelector('.tune'), 400)
  }
ok('a color none of the others has', swatches().findIndex((e) => e.checked) === 0, swatches().findIndex((e) => e.checked))
{
  // The ring of the chosen color reaches out of its row.
  const cut = []
  for (let e = swatches()[0].parentElement; e && e !== D().parentElement; e = e.parentElement) if (getComputedStyle(e).overflow !== 'visible') cut.push(e.className)
  ok('nothing cuts off its ring', !cut.length, cut)
}
await press(swatches()[3], 200)
await shade('End')
D().querySelector('form').requestSubmit()
await z(600)
ok('a new one, in the color and shade you chose', up() === 'backend,client,design system' && __tags.colors['design system'] === 'oklch(0.390 0.130 300)' && glass(peg('design system').querySelector('.sticker')) === __tags.colors['design system'], [up(), __tags.colors])

// Carried with the mouse.
const acts2 = () => __calls.filter((c) => c[0] === 'set_tags').length
const point = (e, kind, [x, y]) => e.dispatchEvent(new PointerEvent(kind, { bubbles: true, cancelable: true, button: 0, clientX: x, clientY: y, pointerType: 'mouse' })),
  carry = async (e, to, ms = 700, see = () => 0) => {
    const from = middle(e)
    point(e, 'pointerdown', from)
    let there
    const seen = await film(() => {
      there = (async () => {
        for (let i = 1; i <= 14; i++) {
          point(document.body, 'pointermove', from.map((v, n) => v + ((to[n] - v) * i) / 14))
          await new Promise(requestAnimationFrame)
        }
      })()
    }, 420, see)
    await there // a busy computer takes longer
    await z(40)
    ok('one is in the hand', $$('.carried').length === 1 && $('.carried .sticker').getBoundingClientRect().width > 10)
    const [copy, real] = [$('.carried .sticker'), e.matches('.sticker') ? e : e.querySelector('.sticker')]
    ok('it lies right on the real one', !copy.offsetLeft && !copy.offsetTop && (!real?.isConnected || (copy.offsetHeight === real.offsetHeight && Math.abs(copy.offsetWidth - real.offsetWidth) < 2)), [copy.offsetLeft, copy.offsetTop, copy.offsetWidth, copy.offsetHeight, real?.offsetWidth, real?.offsetHeight])
    if (ms) point(document.body, 'pointerup', to), await z(ms)
    return seen
  },
  // Let go, and look at every frame: it only gets nearer to where it stays, and it is never gone and never twice.
  comesDown = async (n, real) => {
    const at = (e) => ((r) => ({ x: r.left, y: r.top + r.height / 2, h: r.height }))(e.getBoundingClientRect()),
      seen = await film(
        () => point(document.body, 'pointerup', [0, 0]),
        600,
        () => ({ hand: $('.carried') && at($('.carried .sticker:last-child')), lies: !!real() && !real().matches('.hollow') && real().checkVisibility({ opacityProperty: true }) }),
      ),
      end = at(real()),
      hand = seen.filter((f) => f.hand).map((f) => f.hand),
      far = hand.map((h) => Math.hypot(h.x - end.x, h.y - end.y))
    ok(n + ': it comes down and never turns back', hand.length > 3 && far.every((d, i) => !i || d <= far[i - 1] + 0.6), far.map(Math.round))
    ok(n + ': right where it stays', far.at(-1) < 1.2 && Math.abs(hand.at(-1).h - end.h) < 1.2, [far.at(-1), hand.at(-1), end])
    ok(n + ': it is there in every frame', seen.every((f) => f.hand || f.lies) && seen.filter((f) => f.hand && f.lies).length <= 2, seen.map((f) => +!!f.hand + '' + +f.lies).join(' '))
    ok(n + ': and nothing is left', !$('.carried, .hollow, .beam'))
  }
await carry(peg('design system').querySelector('button'), middle(peg('backend')).map((v, n) => v - (n ? 0 : 20)))
ok('drag one to the front', up() === 'design system,backend,client' && set()[C + 'design-tokens'].join() === up() && on('design-tokens') === up() && !$('.carried, .hollow'), [up(), on('design-tokens')])
const lamp = (n) => () => D().querySelector(`.peg:not([inert]) .sticker[title="${n}"]`)
await carry(lamp('client')(), middle(D().querySelector('.tray')), 0)
ok('over the others its place is open, and light runs around them', !!D().querySelector('.tray .hollow') && !!D().querySelector('.low > .beam') && !D().querySelector('.panel .beam, .panel .hollow'))
await comesDown('down', lamp('client'))
ok('down is off', up() === 'design system,backend' && down() === 'client', [up(), down()])
await carry(lamp('client')(), middle(D().querySelector('.panel')), 0)
ok('and so it is over the screen', !!D().querySelector('.panel .hollow') && !!D().querySelector('.panel > .beam') && !D().querySelector('.low .beam, .tray .hollow'))
await comesDown('up', lamp('client'))
ok('and up is on', up().split(',').sort().join() === 'backend,client,design system' && down() === '', up())
await carry(lamp('client')(), ((b) => [b.right + 20, b.top + b.height / 2])([...D().querySelectorAll('.panel .peg')].at(-1).getBoundingClientRect()), 700)
ok('drag it to the end', up() === 'design system,backend,client', up())
{
  const was = up(),
    calls = acts2()
  await carry(lamp('client')(), middle(D().querySelector('.tray')), 0)
  document.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true, cancelable: true }))
  await z(500)
  ok('Escape gives it back, and changes nothing', up() === was && !$('.carried, .hollow, .beam') && !!D() && acts2() === calls, [up(), acts2(), calls])
}
await press(peg('backend').querySelector('button'), 600)
await press(peg('client').querySelector('button'), 600)
ok('a press takes one off', up() === 'design system' && down() === 'client,backend', [up(), down()])
await esc()
ok('it is in the shelf', /design system 1/.test(shelf()), shelf())

// The shelf.
const kept = () => JSON.parse(localStorage.getItem('tags') ?? '[]').join(),
  short = () => $$('.shelf .peg:not([inert]) .sticker').length
if ($('.drawer')) {
  const tall = $('.shelf .clip').offsetHeight
  await press($('.drawer'), 500)
  ok('the drawer has the rest', $('.shelf .clip').offsetHeight > tall && !$('.shelf [inert]'), [tall, $('.shelf .clip').offsetHeight])
}
await carry(strip('backend'), middle(strip('client')).map((v, n) => v - (n ? 0 : 14)))
ok('drag them into your order', kept().startsWith('backend,client') && shelf().startsWith('backend 2,client 3'), [kept(), shelf()])
strip('backend').dispatchEvent(new KeyboardEvent('keydown', { key: 'ArrowRight', altKey: true, bubbles: true, cancelable: true }))
await z(400)
ok('or with Alt and an arrow', kept().startsWith('client,backend') && document.activeElement === strip('backend'), kept())
{
  const e = row('design-tokens')
  e.scrollIntoView({ block: 'center' })
  await z(200)
  await carry(strip('client'), middle(e.querySelector('strong')), 0)
  ok('over a repo it shows where it goes', e.matches('.taking') && !!e.querySelector('.hollow') && !!e.querySelector('.beam') && row('billing-api').matches('.has'), e.className)
  ok('and it stays over the list too', strip('client').checkVisibility() && !strip('client').matches('.hollow'))
  const asked = [],
    through = __TAURI_INTERNALS__.invoke
  __TAURI_INTERNALS__.invoke = (c, a) => (asked.push(c), through(c, a))
  await comesDown('on a repo', () => row('design-tokens').querySelector('.marks .sticker[title*="client"]'))
  ok('and there it is', on('design-tokens') === 'design system,client' && !$('.taking, .has') && listed() === every, on('design-tokens'))
  ok('without reading all repos again', asked.includes('set_tags') && !asked.includes('load'), asked)
  __TAURI_INTERNALS__.invoke = through
}
{
  // Off a repo again: back on it, to another one, or away.
  const mark = (repo, n) => [...row(repo).querySelectorAll('.marks .sticker')].find((e) => e.querySelector('span').textContent === n),
    title = middle(row('design-tokens').querySelector('strong'))
  let calls = acts2()
  await carry(mark('design-tokens', 'client'), title, 0)
  ok('over its own repo its place is open', row('design-tokens').matches('.taking') && mark('design-tokens', 'client').matches('.hollow') && $$('.hollow').length === 1 && row('billing-api').matches('.has') && !row('design-tokens').matches('.has'))
  await comesDown('back on its repo', () => mark('design-tokens', 'client'))
  ok('and nothing is changed', on('design-tokens') === 'design system,client' && acts2() === calls, [on('design-tokens'), acts2(), calls])
  await carry(mark('design-tokens', 'design system'), middle(strip('client')), 0)
  ok('away from it no repo takes it, and its place stays', !$('.taking') && mark('design-tokens', 'design system').matches('.hollow'))
  document.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true, cancelable: true }))
  await z(500)
  ok('Escape puts it back', on('design-tokens') === 'design system,client' && acts2() === calls && !$('.carried, .hollow, .taking'), on('design-tokens'))
  await carry(mark('design-tokens', 'design system'), middle(strip('client')), 0)
  const left = () => Math.round(mark('design-tokens', 'client').getBoundingClientRect().left),
    seen = await film(() => point(document.body, 'pointerup', [0, 0]), 500, left)
  ok('let go there and it is off', on('design-tokens') === 'client' && set()[C + 'design-tokens'].join() === 'client' && !$('.carried, .hollow') && listed() === every && !D(), on('design-tokens'))
  ok('and the others close up', between(seen), seen)
  calls = acts2()
  const other = row('mobile-app') ? 'mobile-app' : 'dotfiles'
  row(other).scrollIntoView({ block: 'nearest' })
  await z(200)
  await carry(mark('design-tokens', 'client'), middle(row(other).querySelector('strong')), 0)
  ok('another repo takes it', row(other).matches('.taking') && !!row(other).querySelector('.hollow'))
  await comesDown('on another repo', () => mark(other, 'client'))
  ok('and there it is, in one go', on('design-tokens') === '' && on(other).split(',').includes('client') && acts2() === calls + 1, [on('design-tokens'), on(other), acts2(), calls])
  await __TAURI_INTERNALS__.invoke('set_tags', { tags: { [C + other]: [], [C + 'design-tokens']: ['design system'] }, colors: {} })
  await back(700)
}
{
  await carry(strip('client'), middle(row('design-tokens')), 0)
  document.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true, cancelable: true }))
  await z(500)
  ok('Escape lets it go back', on('design-tokens') === 'design system' && !$('.carried, .taking'), on('design-tokens'))
}

// The window with all of them.
const maker = () => D().querySelector('.maker .sticker'),
  field = () => D().querySelector('form .field'),
  all = () => [...D().querySelectorAll('.tray .peg[data-name]:not([inert])')].map((e) => e.dataset.name).join(),
  lampOf = (n) => () => D().querySelector(`.tray .peg[data-name="${n}"]:not([inert]) .sticker`)
await press($('.ends .key.add'), 700)
fit('all tags')
ok('it is ready for a new one', document.activeElement === field() && !field().value && burns(maker()) === 0 && all() === kept(), [all(), kept()])
type(field(), 'someday')
await z(600)
ok('its light is on when it has a name', burns(maker()) === 1 && maker().innerText.trim() === 'someday')
await press([...D().querySelectorAll('.swatch input')][4], 200)
{
  await press(D().querySelector('.tune'), 600)
  D().querySelector('.knob [role=slider]').dispatchEvent(new KeyboardEvent('keydown', { key: 'Home', bubbles: true, cancelable: true }))
  await z(200)
  const box = D().querySelector('.knob').getBoundingClientRect()
  ok('the knob fits', box.left >= 0 && box.right <= innerWidth && box.bottom <= innerHeight, box)
  await press(D().querySelector('.tune'), 400)
}
{
  // The big one on the screen goes down into its place, and nothing jumps from line to line.
  const spots = () => Object.fromEntries([...D().querySelectorAll('.tray .peg[data-name]:not([inert])')].map((e) => [e.dataset.name, e.getBoundingClientRect()])),
    seen = await film(
      () => D().querySelector('form').requestSubmit(),
      800,
      () => ({ hand: $('.carried .sticker')?.getBoundingClientRect(), lies: !!lampOf('someday')() && !lampOf('someday')().matches('.hollow'), bar: [...D().querySelectorAll('.tray')].map((e) => e.clientWidth).join(), at: spots() }),
    ),
    hand = seen.filter((f) => f.hand).map((f) => f.hand),
    end = lampOf('someday')().getBoundingClientRect(),
    steps = Object.keys(seen[0].at).map((n) => Math.max(...seen.map((f, i) => (i && f.at[n] && seen[i - 1].at[n] ? Math.abs(f.at[n].top - seen[i - 1].at[n].top) : 0))))
  ok('a new one flies from the screen', hand.length > 6 && hand[0].height > 45 && hand[0].top < D().querySelector('form').getBoundingClientRect().top, [hand.length, hand[0]])
  ok('and lies down in its place', Math.hypot(hand.at(-1).left - end.left, hand.at(-1).top - end.top) < 2.5, [hand.at(-1), end])
  ok('it is there in every frame', seen.every((f) => f.hand || f.lies), seen.map((f) => +!!f.hand + '' + +f.lies).join(' '))
  ok('and none jumps to another line', steps.every((far) => far < 34), steps)
}
ok('a new one comes first, without a repo, in its color and shade', all().startsWith('someday,') && kept().startsWith('someday,') && __tags.colors.someday === 'oklch(0.840 0.130 215)' && shelf().startsWith('someday 0') && !field().value, [all(), __tags.colors.someday])
type(field(), 'CLIENT')
await z(300)
ok('not one that is there', /client/.test(D().querySelector('.twin').innerText))
D().querySelector('form').requestSubmit()
await z(400)
ok('but it opens that one', field().value === 'client' && lampOf('client')().matches('.lit') && burns(maker()) === 1 && /billing-api/.test(D().querySelector('.who').innerText), field().value)
await press(lampOf('someday')(), 400)
ok('press another and that one is open', field().value === 'someday' && glass(maker()) === __tags.colors.someday && D().querySelectorAll('.tray .lit').length === 1)
await press([...D().querySelectorAll('.swatch input')][2], 400)
ok('its color changes at once, everywhere', __tags.colors.someday === 'oklch(0.840 0.130 350)' && glass(strip('someday')) === __tags.colors.someday && glass(lampOf('someday')()) === __tags.colors.someday, __tags.colors.someday)
type(field(), 'soon')
await z(300)
field().dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true, cancelable: true }))
await z(200)
ok('Escape gives the name back, and the window stays', !!D() && field().value === 'someday')
type(field(), 'soon')
D().querySelector('form').requestSubmit()
await z(500)
ok('another name, in the same place', all().startsWith('soon,') && !__tags.colors.someday && field().value === 'soon' && lampOf('soon')().matches('.lit'), [all(), field().value])
await carry(lampOf('soon')(), middle(lampOf('client')()).map((v, n) => v + (n ? 0 : 24)), 0)
ok('its place is open while you hold it', D().querySelectorAll('.tray .hollow').length === 1)
await comesDown('in the window', lampOf('soon'))
ok('drag it to another place', !all().startsWith('soon,') && kept() === all() && shelf().replace(/ \d+\*?/g, '').startsWith(all()), [all(), kept(), shelf()])
ok('there is orange', D().querySelectorAll('.swatch').length === 8)
await press(D().querySelector('.acts .key'), 600)
ok('it goes, and the next one is open', !all().includes('soon') && !!field().value && !strip('soon') && !!act(), [all(), field().value])
await press(act(), 600)
ok('and comes back to its place', all().includes('soon') && kept().replace('soon', '') !== kept(), all())
lampOf('soon')().dispatchEvent(new KeyboardEvent('keydown', { key: 'Delete', bubbles: true, cancelable: true }))
await z(500)
ok('or with the key that deletes', !all().includes('soon'), all())
await clear()
await esc()
ok('and it shuts', !D())
for (const n of ['HR', '2026']) __tags.colors[n] = 'oklch(0.705 0.190 52)'
for (const n of ['a', 'b', 'c', 'd', 'e', 'f', 'g', 'h', 'i', 'j', 'k', 'l', 'm', 'n']) __tags.colors['more tags ' + n] = 'oklch(0.615 0.190 215)'
await back(700)
if ($('.drawer.open')) await press($('.drawer'), 500)
{
  // Where the letters are drawn, not their box: from the middle of the glass.
  const pen = document.createElement('canvas').getContext('2d'),
    off = (e) => {
      const look = getComputedStyle(e),
        line = document.createElement('i')
      pen.font = `${look.fontWeight} ${look.fontSize} ${look.fontFamily}`
      const { actualBoundingBoxAscent: up, actualBoundingBoxDescent: down } = pen.measureText(e.textContent)
      line.style.cssText = 'display:inline-block;width:0;height:0'
      e.append(line)
      const y = line.getBoundingClientRect().bottom - (up - down) / 2 - middle(e.closest('.sticker'))[1]
      line.remove()
      return y
    },
    seen = strips().filter((e) => /^(HR|2026|client)$/.test(e.querySelector('span').textContent)).flatMap((e) => [...e.querySelectorAll('span, small')].map((s) => [s.textContent, off(s)]))
  ok('names and numbers are in the middle of the glass', seen.length === 6 && seen.every(([, y]) => Math.abs(y) < 1.1), seen)
}
ok('many stay on one line', $('.shelf .clip').offsetHeight === 60 && short() < strips().length && new Set(strips().filter((e) => !e.closest('[inert]')).map((e) => e.getBoundingClientRect().top)).size === 1, [short(), strips().length, $('.shelf .clip').offsetHeight])
ok('and nothing of the others shows', strips().filter((e) => e.closest('[inert]')).every((e) => !e.checkVisibility({ opacityProperty: true })))
{
  const line = $('.shelf .line'),
    all = await film(() => $('.drawer').click(), 500, () => [$('.shelf .clip').offsetHeight, line.offsetHeight, line.matches('.long')]),
    seen = all.map((x) => x[0])
  ok('the drawer glides open', between(seen) && !$('.shelf [inert]'), seen)
  ok('what is in it keeps its size, so it is drawn once', new Set(all.slice(1).map((x) => x[1])).size === 1 && line.offsetHeight === seen.at(-1), all)
  ok('and its bar is there from the start, if there is more', new Set(all.slice(1).map((x) => x[2])).size === 1 && line.matches('.long') === line.scrollHeight > line.clientHeight && line.offsetWidth - line.clientWidth === (line.matches('.long') ? 14 : 0), [all, line.scrollHeight, line.clientHeight])
  const mask = getComputedStyle(line).webkitMaskImage
  line.scrollTop = 9
  await z(100)
  ok('to scroll changes nothing that is drawn', getComputedStyle(line).webkitMaskImage === mask && !line.getAttribute('style'), line.getAttribute('style'))
  line.scrollTop = 0
}
await press(row('billing-api').querySelector('.stick'), 700)
{
  const tray = D().querySelector('.tray')
  ok('a bar beside the others too', tray.offsetWidth - tray.clientWidth === (tray.scrollHeight > tray.clientHeight ? 14 : 0), [tray.scrollHeight, tray.clientHeight, tray.offsetWidth - tray.clientWidth])
}
await esc()
await press(strip('more tags n'), 400)
await press($('.drawer'), 500)
ok('the one that burns is on the line when it is shut', !strip('more tags n').closest('[inert]') && strip('more tags n').matches('.lit'))
await press(strip('more tags n'), 300)
for (const n of Object.keys(__tags.colors)) if (/more tags/.test(n)) delete __tags.colors[n]
await back(700)

// One tag on many repos.
await cmdk()
type(pal().querySelector('input'), __th?.['Tag repos'] ?? 'Tag repos')
await z(200)
await press(pal().querySelector('.way'), 1000)
fits('a new tag')
const save = () => D().querySelector('footer .main'),
  big = () => D().querySelector('.maker .sticker')
ok('needs a name', save().disabled && burns(big()) === 0)
type(D().querySelector('.name'), 'later')
type(D().querySelector('.find input'), 'e-')
await z(200)
const few = D().querySelectorAll('.picks input').length
await press(D().querySelector('.find .button'), 200)
ok('takes all it found', few > 0 && few < 10 && [...D().querySelectorAll('.picks input')].every((e) => e.checked) && !save().disabled, few)
await press(swatches()[2], 500)
ok('and shows it burning in its color', big().innerText.trim() === 'later' && burns(big()) === 1 && glass(big()) === 'oklch(0.615 0.190 350)', [big().innerText, burns(big()), glass(big())])
await shade('Home')
await press(save(), 700)
ok('a new group, and there it is', !D() && listed().split(',').length === few && new RegExp(`later ${few}\\*`).test(shelf()), [listed(), shelf()])

// Another name, onto one that is there.
ok('in the shade you chose', glass(strip('later')) === 'oklch(0.840 0.130 350)', glass(strip('later')))
await press($('.ends .key.rename'), 900)
ok('knows what it had', glass(big()) === 'oklch(0.840 0.130 350)' && field().value === 'later')
await press(D().querySelector('.acts .button'), 900)
ok('its repos open over that', D().querySelectorAll('.picks input:checked').length === few && !D().querySelector('.name') && $$('dialog[open]').length === 2, D().querySelectorAll('.picks input:checked').length)
fits('its repos')
await press(D().querySelector('.picks input:checked'), 200)
await press(save(), 700)
ok('one less', new RegExp(`later ${few - 1}`).test(shelf()) && field().value === 'later', shelf())
type(field(), 'Client')
await z(200)
ok('says that two become one', /client/.test(D().querySelector('.twin').innerText))
D().querySelector('form').requestSubmit()
await z(500)
ok('and it is that one now', field().value === 'client' && !all().includes('later'), [field().value, all()])
await esc()
await z(300)
ok('and they do', !strip('later') && !strip('Client') && strip('client')?.matches('.lit') && listed().includes('checkout-web'), [shelf(), listed()])

// Away and back.
const had = listed(),
  was = glass(strip('client'))
strip('client').dispatchEvent(new MouseEvent('contextmenu', { bubbles: true, cancelable: true, clientX: 60, clientY: 140 }))
await z(400)
$$('[popover]:not(dialog):popover-open [role=option]').at(-1).click()
await z(600)
ok('a tag goes', !strip('client') && listed() === every && !!act(), [shelf(), listed()])
await press(act(), 600)
ok('and comes back, still the one you look at', listed() === had && glass(strip('client')) === was && was === 'oklch(0.840 0.130 350)', [listed(), had, was, glass(strip('client'))])

// The app reads the repos while a tag is being saved, and gets the old ones.
{
  const through = __TAURI_INTERNALS__.invoke
  __TAURI_INTERNALS__.invoke = async (c, a) => (c === 'set_tags' && (await z(400)), through(c, a))
  row('design-tokens').querySelector('.stick').click()
  await z(600)
  lamp('backend')().click()
  window.dispatchEvent(new Event('focus'))
  await z(1200)
  ok('it is not lost when the app reads meanwhile', on('design-tokens').split(',').includes('backend') && up().split(',').includes('backend'), on('design-tokens'))
  await press(lamp('backend')(), 900)
  await esc()
  __TAURI_INTERNALS__.invoke = through
}

// It goes wrong.
__tags.fail = 'Disk full'
await press(row('billing-api').querySelector('.stick'), 600)
await press(D().querySelector('.panel .sticker'), 700)
ok('an error is told, and the tags are as they were', /Disk full/.test(toasts().join()) && on('billing-api') === 'backend,client', [toasts(), on('billing-api')])
__tags.fail = ''
await esc()
await clear()

await cmdk()
type(pal().querySelector('input'), 'backend')
await z(200)
const found = [...pal().querySelectorAll('.way .label')].map((e) => e.innerText.trim())
ok('find a command knows it, and its repos', found[0] === 'backend' && found.includes('search-worker'), found)
await press(pal().querySelector('.way'), 600)
ok('and goes there', listed() === 'billing-api,search-worker', listed())

for (const i of [1, 2, 0]) {
  $$('.switch input')[i].click()
  await z(400)
  inside('they fit in layout ' + i)
}
// The last one goes, and the shelf with it.
await __TAURI_INTERNALS__.invoke('set_tags', { tags: Object.fromEntries(Object.keys(__tags.on).map((p) => [p, []])), colors: Object.fromEntries(Object.keys(__tags.colors).map((n) => [n, ''])) })
await back(900)
ok('without tags there is no shelf', !$('.shelf') && listed() === every, listed())
