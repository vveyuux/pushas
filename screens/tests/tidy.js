await openRepo('billing-api')
await press(D().querySelectorAll('.bar input')[1], 700)
await press(by(T0.tidy), 700)
const cards = () => [...D().querySelectorAll('.tidy .card')],
  says = () => cards().map((c) => c.querySelector('strong').innerText.slice(0, 12)),
  apply = () => D().querySelector('.tidy footer .main'),
  key = (i, k) => cards()[i].querySelector('.keys .' + k)
ok('a card for each commit', cards().length === 6 && cards().filter((c) => c.classList.contains('locked')).length === 2, says())
ok('nothing to do yet', apply().disabled)
fit('tidy')
await press(key(0, 'join'), 500)
ok('goes into the one below', cards().length === 5 && cards()[0].querySelectorAll('.slip').length === 1 && !apply().disabled, says())
ok('counts them', /4.*3/.test(D().querySelector('.tidy .screen').getAttribute('aria-label')), D().querySelector('.tidy .screen').getAttribute('aria-label'))
fit('one in another')
await press(cards()[0].querySelector('.slip .undo'), 500)
ok('comes out again', cards().length === 6 && apply().disabled, says())
{
  const c = cards()[0],
    b = c.getBoundingClientRect(),
    x = b.left + 60,
    y = b.top + 20,
    pe = (t, yy, el = window) => el.dispatchEvent(new PointerEvent(t, { bubbles: true, cancelable: true, clientX: x, clientY: yy, button: 0 }))
  pe('pointerdown', y, c)
  pe('pointermove', y + 20)
  pe('pointermove', y + 130)
  await z(300)
  const t = cards()[1].getBoundingClientRect().top
  ok('the others make room', t < b.bottom && cards()[0].classList.contains('held'), [t, b.bottom])
  pe('pointerup', y + 130)
  await z(450)
  ok('drops where you let go', says()[2] === 'Fix a typo', says())
  ok(
    'and lies still',
    cards().every((c) => !c.style.transform || c.style.transform === 'none'),
    cards().map((c) => c.style.transform),
  )
}
D().querySelector('.tidy .list').focus()
await hold({ key: 'ArrowUp', altKey: true }, 400)
ok('moves by key', says()[1] === 'Fix a typo', says())
await hold({ key: 'ArrowUp', altKey: true }, 400)
ok('all the way back', apply().disabled, says())
await press(key(2, 'trash'), 400)
ok('one left out stays to see', cards()[2].classList.contains('dropped') && !apply().disabled)
await press(key(2, 'undo'), 400)
ok('and comes back', apply().disabled)
await press(key(1, 'rename'), 500)
const words = () => D().querySelector('.tidy .words')
ok('opens its words', words()?.querySelector('input').value === 'Add invoice export' && document.activeElement === words().querySelector('input'))
fit('writing')
type(words().querySelector('input'), '')
await z(100)
ok('not without words', apply().disabled)
type(words().querySelector('input'), 'Export invoices')
await z(100)
await hold({ key: 'Enter' }, 400)
ok('closes by key', !words() && says()[1] === 'Export invoi', says())
await press(key(2, 'join'), 500)
await press(apply(), 900)
ok(
  'tells git all of it',
  acted().act === 'rewrite' &&
    acted()
      .steps.map((s) => s.how)
      .join() === 'keep,join,keep,keep' &&
    acted().steps[2].message.startsWith('Export invoices\n\nExports'),
  acted(),
)
ok('says so and goes back', toasts().length === 1 && !D().querySelector('.tidy .card') && !!act(), toasts())
await press(act(), 700)
ok('and brings it back', acted().act === 'rewind', acted())
await clear()
await press(by(T0.tidy), 700)
F.say = false
await press(D().querySelector('.shelf .button'), 500)
ok('asks about those on the host', /GitHub/.test(F.asked.at(-1)) && cards().filter((c) => c.classList.contains('locked')).length === 2, F.asked)
F.say = true
await press(D().querySelector('.shelf .button'), 500)
ok('then they are free', !cards().some((c) => c.classList.contains('locked')))
await press(key(4, 'trash'), 400)
await press(apply(), 900)
ok('says that it goes over the host', acted().act === 'anyway' && acted().deed.act === 'rewrite' && acted().deed.steps.length === 6, acted())
await clear()
