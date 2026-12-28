localStorage.removeItem('diff')
await openRepo('billing-api')
await press(file('App.svelte'), 500)
const V = () => D().querySelector('.right .view'),
  L = (k) =>
    [...V().querySelectorAll('.' + k)].filter((e) => e.matches('.line,.half')).sort((a, b) => a.getBoundingClientRect().top - b.getBoundingClientRect().top),
  pe = (t, el, o = {}, at = window) => {
    const b = el.getBoundingClientRect()
    at.dispatchEvent(new PointerEvent(t, { bubbles: true, cancelable: true, clientX: b.left + 8, clientY: b.top + 8, button: 0, ...o }))
  },
  tap = async (el, o) => {
    const g = el.querySelector('.gutter')
    pe('pointerdown', g, o, g)
    pe('pointerup', g)
    await z(120)
  },
  on = () => V().querySelectorAll('.chosen').length,
  keyH = (k) => V().querySelector('.line.head .' + k)
ok('code has colors', V().querySelectorAll('.word').length > 2 && V().querySelectorAll('.call').length > 0)
ok('and what changed is marked', V().querySelectorAll('mark').length > 0)
await tap(L('add')[0])
ok('chooses a line', on() === 1 && /1/.test(keyH('add').getAttribute('aria-label')), keyH('add').getAttribute('aria-label'))
await tap(L('add')[0])
ok('and lets it go', on() === 0)
{
  const g = L('del')[0].querySelector('.gutter'),
    e = L('add')[1]
  pe('pointerdown', g, {}, g)
  pe('pointermove', e)
  await z(150)
  pe('pointerup', e)
  await z(100)
  ok('drags over four', on() === 4, on())
}
await tap(L('del')[0])
await tap(L('del')[1])
ok('two stay', on() === 2, on())
fit('lines')
await press(keyH('add'), 500)
ok('stages only those', acted().act === 'lines' && acted().how === 'stage' && JSON.stringify(Object.values(acted().picks)[0]) === '[3,4]', acted())
V().focus()
await hold({ key: 'Escape' }, 150)
ok('escape lets them go', on() === 0 && !!D().querySelector('.changes'), on())
await hold({ key: 'ArrowDown' }, 80)
await hold({ key: ' ' }, 80)
await hold({ key: 'ArrowDown', shiftKey: true }, 120)
ok('by key too', on() >= 1, on())
await hold({ key: 'Escape' }, 150)
await tap(L('add')[0])
await press(keyH('undo'), 500)
ok('discards one line', acted().how === 'discard' && !!act(), acted())
await press(act(), 500)
ok('and brings it back', acted().act === 'patch')
await clear()
const m = () => D().querySelector('.right .diff header .trigger'),
  big = V().clientWidth >= 460
if (on()) {
  V().focus()
  await hold({ key: 'Escape' }, 120)
}
if (big) {
  await menu(m(), 0)
  ok('side by side', V().querySelectorAll('.pair').length > 0)
}
fit('side by side')
if (big) {
  const p = V().querySelectorAll('.pair')
  ok(
    'old and new next to each other',
    [...p].some((e) => e.querySelector('.half.del') && e.querySelector('.half.add')),
  )
  await tap(L('add')[0])
  ok('chooses there too', on() === 1)
  await hold({ key: 'Escape' }, 100)
  await menu(m(), 0)
}
ok('and back', !V().querySelector('.pair'))
const sp = big ? 1 : 0
await menu(m(), sp)
await z(300)
ok('without spaces nothing can be staged in parts', !keyH('add') && JSON.parse(localStorage.getItem('diff')).blind === true)
await menu(m(), sp)
await z(300)
ok('and then again', !!keyH('add'))
