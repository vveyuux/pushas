// The repos in line: by name, by your last commit, by tag, or as you drag them.
const middle = (e) => ((r) => [r.left + r.width / 2, r.top + r.height / 2])(e.getBoundingClientRect()),
  items = () => $$('.list .item').filter((e) => !e.hidden),
  name = (e) => e.dataset.path.split('/').pop(),
  order = () => items().map(name).join(),
  point = (e, type, x, y) => e.dispatchEvent(new PointerEvent(type, { bubbles: true, cancelable: true, button: 0, clientX: x, clientY: y, pointerType: 'mouse' })),
  by = async (n) => {
    await press($('.sorts'), 400)
    await press([...$$('[role=listbox].open [role=option]')][n], 700)
  },
  // Takes one by its left end to where another is, and looks at every frame.
  drag = async (a, b, end = 'pointerup', grip = a) => {
    // Away from the edges, where the list comes along.
    const view = $(innerWidth > 820 ? '.list' : '.cards')
    view.scrollTop += a.getBoundingClientRect().top - view.getBoundingClientRect().top - 10
    await z(120)
    const [from, to] = [a.getBoundingClientRect(), b.getBoundingClientRect()],
      box = grip.getBoundingClientRect(),
      [x, y] = grip === a ? [from.left + 12, from.top + from.height / 2] : middle(grip),
      [dx, dy] = [to.left - from.left, to.top + to.height / 2 - from.top - from.height / 2],
      far = dy + Math.sign(dy) * 8,
      seen = [],
      look = () => seen.push(new Map(items().map((e) => [name(e), e.getBoundingClientRect()])))
    point(grip, 'pointerdown', x, y)
    for (let i = 1; i <= 14; i++) {
      point(grip, 'pointermove', x + (dx * i) / 14, y + (far * i) / 14)
      await new Promise(requestAnimationFrame)
      look()
    }
    seen.held = [$$('.item.held').map(name).join(), seen.at(-1).get(name(a)).top - from.top, far]
    await film(() => {}, 300, look)
    if (end === 'Escape') window.dispatchEvent(new KeyboardEvent('keydown', { key: end, bubbles: true, cancelable: true }))
    else point(grip, end, x + dx, y + far)
    await film(() => {}, 500, look)
    return seen
  },
  step = (seen, n) => Math.max(...seen.slice(1).map((all, i) => Math.hypot(all.get(n).left - seen[i].get(n).left, all.get(n).top - seen[i].get(n).top)))
const first = order(),
  names = first.split(',')
ok('by name at first', first === [...names].sort().join() && !localStorage.getItem('repo-sort'), first)
await press($('.sorts'), 400)
ok('there are four ways', $$('[role=listbox].open [role=option]').length === 4)
{
  const r = $('[role=listbox].open').getBoundingClientRect(),
    h = $('header')
  ok('the list and the header fit', r.left >= 0 && r.right <= innerWidth && h.scrollWidth <= h.clientWidth + 1 && $('h1').scrollWidth <= $('h1').clientWidth + 1, [r.left, r.right, h.scrollWidth, h.clientWidth, $('h1').scrollWidth, $('h1').clientWidth])
}
await press($('.sorts'), 400)
await by(2)
ok('where you committed last is on top, and where you never did is last', order() === [...names.toSpliced(2, 1).reverse(), names[2]].join() && localStorage.getItem('repo-sort') === 'latest', order())
await by(3)
{
  const line = [...$$('.shelf .sticker')].filter((e) => e.querySelector('small')).map((e) => e.querySelector('span').textContent.trim()),
    spot = (e) => Math.min(99, ...__tags.on[e.dataset.path]?.map((t) => line.indexOf(t)) ?? [99]),
    all = items().map(spot)
  ok('by tag, as they lie over the list, and those without one are last', all.every((n, i) => !i || n >= all[i - 1]) && all[0] < 99, [all, line])
}
await by(1)
ok('and back by name', order() === first, order())

const [a, b, c] = items()
let seen = await drag(a, b)
ok('one in your hand follows it', seen.held[0] === names[0] && Math.abs(seen.held[1] - seen.held[2]) < 40, seen.held)
ok('they change places', order() === [names[1], names[0], ...names.slice(2)].join(), order())
ok('and nothing jumps', step(seen, names[1]) < 60 && step(seen, names[0]) < 60, [step(seen, names[0]), step(seen, names[1])])
ok('from then on it is your own order', localStorage.getItem('repo-sort') === 'mine' && JSON.parse(localStorage.getItem('repo-order')).length === names.length && !$('.moving') && !!act())
await press(act(), 600)
ok('Undo sorts them as before', order() === first && localStorage.getItem('repo-sort') === 'name', order())
await drag(items()[0], items()[1], 'Escape')
ok('Escape puts it back', order() === first && localStorage.getItem('repo-sort') === 'name' && !$('.moving'), order())
await drag(items()[0], items()[1])
await clear()
const mine = order()
items()[1].querySelector('.open').dispatchEvent(new KeyboardEvent('keydown', { key: 'ArrowUp', altKey: true, bubbles: true, cancelable: true }))
await z(600)
ok('Alt and an arrow does it too', order() === first, order())
if (items()[0].querySelector('.marks .sticker')) {
  await drag(items()[0], items()[1], 'Escape', items()[0].querySelector('.marks .sticker'))
  ok('a tag comes along by itself, not with its repo', order() === first && !$('.carried'), order())
}
await by(1)
await by(0)
ok('your own order is kept', order() === first && localStorage.getItem('repo-sort') === 'mine' && mine !== first)

// Only some of them are there. The others stay where they were.
$$('.shelf .sticker')[0].click()
await z(700)
const some = order().split(',')
if (some.length > 1) {
  await drag(items()[0], items()[1])
  ok('also when only some are shown', order() === [some[1], some[0], ...some.slice(2)].join(), order())
}
$$('.shelf .sticker.lit')[0].click()
await z(700)
{
  const rest = order().split(',').filter((n) => !some.includes(n))
  ok('and the others are in line as before', rest.join() === names.filter((n) => !some.includes(n)).join() && order().split(',').length === names.length, order())
}
await press($$('.switch input')[2], 800)
{
  const whose = () => items().map((e) => e.querySelector('.remote')?.textContent.split('/')[0].trim()).join(),
    was = whose()
  await drag(items()[0], items().at(3))
  ok('by owner it stays with its owner', whose() === was, [whose(), was])
}
await clear()
