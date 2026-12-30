await openRepo('billing-api')
const V = () => D().querySelector('.compare'),
  files = () => V().querySelectorAll('.file').length,
  cw = T0.compare.replace(/ ?\{name\}.*/, ''),
  aside = async () => {
    const b = D().querySelector('.bar .branch')
    if (!b.disabled && !D().querySelector('.room.aside')) await press(b, 450)
  }
await aside()
await menu(ref('feature/refunds').querySelector('.trigger'), cw)
await z(400)
ok(
  'opens next to each other',
  !!V() && last('compare').from === 'HEAD' && last('compare').to === 'refs/heads/feature/refunds' && last('compare').since === true,
  last('compare'),
)
const b = D().querySelector('.bar .branch')
if (!b.disabled && D().querySelector('.room.aside')) await press(b, 450)
ok('its files', files() === 3 && V().querySelectorAll('.line.add').length > 0, files())
fit('compare')
await press(V().querySelectorAll('.left input')[1], 500)
ok('all that differs', last('compare').since === false && files() === 5, last('compare'))
await press(by(T0.swap, V()), 500)
ok('the other way', last('compare').from === 'refs/heads/feature/refunds' && last('compare').to === 'HEAD', last('compare'))
V().querySelector('.list').focus()
await hold({ key: 'ArrowDown' }, 300)
ok('arrows move', V().querySelectorAll('.file')[1].getAttribute('aria-selected') === 'true' && /refund/.test(V().querySelector('.diff .name').innerText))
W.nodiff = true
await press(by(T0.swap, V()), 500)
ok('says when nothing differs', V().querySelectorAll('.file').length === 0 && !!V().querySelector('.glass p').innerText.trim(), V().innerText)
W.nodiff = false
await press(V().querySelector('.right .close .key,.right header .close'), 500)
ok('closes to the history', !V() && D().querySelectorAll('.bar input')[1].checked)
const r = (i) => D().querySelectorAll('.list .row')[i],
  ev = async (e, o) => {
    e.dispatchEvent(new MouseEvent('click', { bubbles: true, ...o }))
    await z(300)
  },
  tray = () => D().querySelector('.history .tray.up')
await ev(r(1), {})
await ev(r(1), {})
await ev(r(3), { metaKey: true })
ok('two commits', !!tray() && D().querySelectorAll('.row.marked').length === 2)
fit('two commits')
await press(tray().querySelectorAll('.do')[0], 600)
ok('are compared', !!V() && !V().querySelector('.left input') && /^[0-9a-f]{40}$/.test(last('compare').from), last('compare'))
await press(V().querySelector('.right header .close'), 500)
ok('still chosen', !!tray())
{
  await menu(D().querySelector('footer .trigger:not(.spot *)'), cw).catch(() => 0)
  if (V()) {
    await press(D().querySelectorAll('.bar input')[1], 500)
    ok('pressing History again leaves it', !V())
  }
}
await ev(r(1), {})
await ev(r(3), { metaKey: true })
await ev(r(5), { shiftKey: true })
const n = D().querySelectorAll('.row.marked').length
ok('a range', n >= 3, n)
{
  const e = r(4),
    q = e.getBoundingClientRect()
  e.dispatchEvent(new MouseEvent('contextmenu', { bubbles: true, cancelable: true, clientX: q.left + 60, clientY: q.top + 9 }))
  await z(450)
  const o = $$('[popover]:not(dialog):popover-open [role=option]')
  ok(
    'a right click is about all of them',
    o.length === D().querySelectorAll('.tray .do').length && D().querySelectorAll('.row.marked').length === n,
    o.map((e) => e.innerText.trim()),
  )
  await hold({ key: 'Escape' }, 300)
}
D().querySelector('.history .list').focus()
await hold({ key: 'Escape' }, 250)
ok('escape lets go', !tray() && !!D().querySelector('.history'))
await hold({ key: 'ArrowDown', shiftKey: true }, 250)
ok('by key', !!tray() && D().querySelectorAll('.row.marked').length === 2)
await press(tray().querySelector('.close'), 300)
ok('or by the cross', !tray())
