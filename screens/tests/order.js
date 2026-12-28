// The account cards change places by dragging or with Alt and an arrow, and nothing jumps on the way.
const cards = () => $$('aside .slot'),
  names = () => $$('aside article strong').map((e) => e.innerText).join(),
  point = (e, type, x, y) => e.dispatchEvent(new PointerEvent(type, { bubbles: true, cancelable: true, button: 0, clientX: x, clientY: y, pointerType: 'mouse' })),
  sorted = () => __calls.filter((c) => c[0] === 'sort_accounts').map((c) => c[1].ids.join())
if (!cards().length || !cards()[0].checkVisibility()) {
  ok('no cards here', true)
  return out.join('\n')
}
await z(600)
const across = getComputedStyle($('aside')).flexDirection === 'row',
  at = (e) => e.getBoundingClientRect()[across ? 'left' : 'top'],
  size = (e) => e.getBoundingClientRect()[across ? 'width' : 'height'],
  first = names(),
  card = (name) => cards().find((e) => e.querySelector('strong').innerText === name),
  opacity = (e) => +getComputedStyle(e.querySelector('article')).opacity
const drag = async (name, by, up = true) => {
  const pick = card(name).querySelector('.pick'),
    r = pick.getBoundingClientRect(),
    [x, y] = [r.left + 20, r.top + 20],
    to = (d) => (across ? [x + d, y] : [x, y + d])
  point(pick, 'pointerdown', x, y)
  for (let i = 1; i <= 12; i++) {
    point(pick, 'pointermove', ...to((by * i) / 12))
    await new Promise(requestAnimationFrame)
  }
  if (!up) return
  const seen = await film(
    () => {
      point(pick, 'pointerup', ...to(by))
      pick.click()
    },
    520,
    () => $$('aside .slot').map((e) => [e.querySelector('strong').innerText, at(e), opacity(e)]),
  )
  return seen
}
const [a, b] = first.split(',')
await drag(a, 3)
await z(300)
ok('a small move is a click', names() === first && !sorted().length && !!card(a).querySelector('.more'), names())
card(a).querySelector('.pick').click()
await z(500)
const far = at(card(b)) + size(card(b)) - at(card(a)) - size(card(a)) + 4,
  was = at(card(b))
await drag(a, far, false)
await z(260)
const rail = $('aside'),
  bars = getComputedStyle(rail)
ok('no scrollbar comes up for the card in your hand', bars[across ? 'overflowY' : 'overflowX'] === 'hidden', [bars.overflowX, bars.overflowY])
ok('the other one makes room', at(card(b)) < was - 40 && card(a).matches('.held') && names() === first, [at(card(b)), was])
window.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true, cancelable: true }))
await z(500)
ok('Escape puts it back', names() === first && !$('aside').matches('.moving') && Math.abs(at(card(b)) - was) < 0.6 && !sorted().length, names())
const seen = await drag(a, far)
ok('changes places', names().startsWith(`${b},${a}`) && sorted().at(-1)?.startsWith('home,work'), [names(), sorted()])
ok('and that is no click', !card(a).querySelector('.more'))
const jumps = [a, b].map((name) => {
  const way = seen.map((frame) => frame.find((c) => c[0] === name)[1])
  return Math.max(...way.slice(1).map((y, i) => Math.abs(y - way[i])))
})
ok('without a jump', jumps.every((far) => far < 40), jumps)
ok('nor a flash', seen.every((frame) => frame.every((c) => c[2] === 1)), seen.map((frame) => frame.map((c) => c[2])))
await z(400)
ok('and stays', names().startsWith(`${b},${a}`) && !$('aside').matches('.moving'), names())
const pick = card(a).querySelector('.pick')
pick.focus()
pick.dispatchEvent(new KeyboardEvent('keydown', { key: across ? 'ArrowLeft' : 'ArrowUp', altKey: true, bubbles: true, cancelable: true }))
await z(600)
ok('with the keyboard too', names() === first && document.activeElement === pick && sorted().at(-1).startsWith('work,home'), [names(), document.activeElement.className])
const saw = await drag(b, -9999)
ok('no further than the first place', names().startsWith(b) && Math.min(...saw.flat().map((c) => c[1])) >= Math.min(...cards().map(at)) - 1, [names()])
