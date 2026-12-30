await openRepo('billing-api', 1)
await z(700)
ok('opens on the history', D().querySelectorAll('.bar input')[1].checked && D().querySelectorAll('.list .row').length > 5)
fit('history')
{
  // Pointing at a commit dims the other lines, and nothing in the labels.
  const logo = D().querySelector('.list b > i path'),
    line = () => [...D().querySelectorAll('.all > svg path')].map((e) => +getComputedStyle(e).opacity)
  logo.closest('.row').dispatchEvent(new PointerEvent('pointermove', { bubbles: true }))
  await z(350)
  ok('the logo of the host stays when you point at a commit', getComputedStyle(logo).opacity === '1' && line().includes(0.25), [getComputedStyle(logo).opacity, line()])
  type(D().querySelector('.find input'), 'a')
  await z(400)
  ok('and while you search', getComputedStyle(logo).opacity === '1', getComputedStyle(logo).opacity)
  type(D().querySelector('.find input'), '')
  await z(400)
}
const m = () => D().querySelector('footer .trigger'),
  r = (i) => D().querySelectorAll('.list .row')[i],
  names = async () => {
    m().click()
    await z(350)
    const o = $$('[popover]:not(dialog):popover-open [role=option]').map((e) => e.innerText.trim())
    m().click()
    await z(300)
    return o
  }
r(2).click()
await z(400)
const all = await names()
ok('a menu for a commit', all.length >= 5, all)
await menu(m(), T0.here)
ok('a branch on it', !!D().querySelector('form'))
type(D().querySelector('input'), 'from-here')
await z(50)
D().querySelector('form').requestSubmit()
await z(900)
ok('starts there', acted().act === 'branch' && /^[0-9a-f]+$/.test(acted().at), acted())
await clear()
const did = []
for (const i of all.filter((x) => T0.does.some((d) => x.startsWith(d)))) {
  const n = W.acts.length
  await menu(m(), i)
  if (W.acts.length > n) did.push(acted().act)
  await clear()
  if (D().querySelector('form')) await close()
}
ok('and more to do', did.length > 0 && did.every((a) => ['detach', 'pick', 'revert'].includes(a)), [did, all])
r(1).dispatchEvent(new MouseEvent('contextmenu', { bubbles: true, cancelable: true, clientX: 300, clientY: 300 }))
await z(500)
ok('also with the right button', $$('.list[popover]:popover-open').length === 1)
{
  const b = $('.list[popover]:popover-open').getBoundingClientRect()
  ok(
    'right where the pointer is',
    b.left <= 301 && b.right >= 300 && (Math.abs(b.top - 302) < 9 || Math.abs(b.bottom - 298) < 9) && b.right <= innerWidth && b.bottom <= innerHeight,
    [b.left, b.top, b.right, b.bottom, innerWidth, innerHeight],
  )
}
await hold({ key: 'Escape' }, 400)
ok('escape closes only the menu', !$('.list[popover]:popover-open') && !!D())
ok('it says what changed in it', D().querySelector('.deck').classList.contains('open'))
const f = D().querySelector('.deck li button')
ok('files of a commit', !!f)
f.click()
await z(900)
ok(
  'and what changed in one',
  !!code() && code().querySelectorAll('.line.add').length > 0 && !code().querySelector('.line .key'),
)
fit('a file of a commit')
await press(code().querySelector('.key.history'), 900)
ok(
  'the history of a file',
  !D().querySelector('.peek.peeking') && !!D().querySelector('.find .pill') && D().querySelectorAll('.list .row.hit').length > 0,
  D().querySelector('.find').innerText,
)
