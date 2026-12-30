// The tabs change places by dragging or with Alt and an arrow. Nothing jumps, and every page stays as you left it.
const tabs = () => [...D().querySelectorAll('.strip .tab')],
  names = () => tabs().map((e) => e.innerText.trim() + (e.classList.contains('on') ? '*' : '')).join(),
  tab = (n) => tabs().find((e) => e.innerText.trim() === n),
  left = (e) => e.getBoundingClientRect().left + e.parentElement.scrollLeft, // a small window scrolls them
  point = (e, type, x, y) => e.dispatchEvent(new PointerEvent(type, { bubbles: true, cancelable: true, button: 0, clientX: x, clientY: y, pointerType: 'mouse' }))
for (const name of ['billing-api', 'design-tokens', 'search-worker']) {
  await openRepo(name, 1)
  if (name !== 'search-worker') await press(D().querySelector('.home'), 600)
}
const kept = () => JSON.parse(localStorage.getItem('tabs')).map((p) => p.split('/').at(-1)).join()
ok('three tabs', names() === 'billing-api,design-tokens,search-worker*', names())
const page = () => D().querySelector('.page.front'),
  view = page().querySelector('.view .list')
view.scrollTop = 120
await z(200)
const down = view.scrollTop
const drag = async (name, by, up = true) => {
  tab(name).parentElement.scrollLeft = tab(name).offsetLeft - tab(name).parentElement.offsetLeft - 40
  const e = tab(name).querySelector('.name'),
    r = e.getBoundingClientRect(),
    [x, y] = [r.left + 30, r.top + 12]
  point(e, 'pointerdown', x, y)
  for (let i = 1; i <= 12; i++) {
    point(e, 'pointermove', x + (by * i) / 12, y)
    await new Promise(requestAnimationFrame)
  }
  if (!up) return
  return film(
    () => {
      point(e, 'pointerup', x + by, y)
      e.click()
    },
    520,
    () => [tabs().map((e) => [e.innerText.trim(), left(e)]), getComputedStyle(page()).opacity, [...D().querySelectorAll('.page')].filter((e) => !e.hidden).length],
  )
}
const wide = tab('billing-api').offsetWidth,
  was = left(tab('design-tokens'))
await drag('billing-api', wide * 0.8, false)
await z(260)
ok('the others make room', left(tab('design-tokens')) < was - wide * 0.8 && tab('billing-api').matches('.held') && names().startsWith('billing-api,'), [left(tab('design-tokens')), was, wide])
ok('one from the back is a key while you hold it', getComputedStyle(tab('billing-api'), '::after').opacity > 0.9)
document.activeElement.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true, cancelable: true }))
await z(400)
ok('Escape puts it back, and only that', !!D()?.matches('.whole') && names() === 'billing-api,design-tokens,search-worker*' && Math.abs(left(tab('design-tokens')) - was) < 0.6 && !D().querySelector('.moving'), names())
const seen = await drag('billing-api', wide * 0.8)
ok('changes places, and that is no click', names() === 'design-tokens,billing-api,search-worker*', names())
const jumps = ['billing-api', 'design-tokens', 'search-worker'].map((name) => {
  const way = seen.map((frame) => frame[0].find((c) => c[0] === name)[1])
  return Math.max(...way.slice(1).map((x, i) => Math.abs(x - way[i])))
})
ok('without a jump', jumps.every((far) => far < 40), jumps)
ok('nor a flash of the page', seen.every((frame) => frame[1] === '1' && frame[2] === 1), seen.map((frame) => frame.slice(1)))
ok('it is kept', kept() === 'design-tokens,billing-api,search-worker', kept())
await drag('search-worker', -9999)
await z(100)
ok('the one in front too, no further than the first place', names() === 'search-worker*,design-tokens,billing-api', names())
ok('its page is where you were', page().querySelector('.view .list') === view && view.scrollTop === down && down > 0, [view.scrollTop, down])
await hold({ key: '2', metaKey: true }, 700)
ok('a number goes by the new order', names() === 'search-worker,design-tokens*,billing-api', names())
const at = tab('design-tokens').querySelector('.name')
at.focus()
await hold({ key: 'ArrowRight', altKey: true }, 600)
ok('with the keyboard too', names() === 'search-worker,billing-api,design-tokens*' && document.activeElement === at, [names(), document.activeElement.className])
await hold({ key: 'ArrowRight', altKey: true }, 400)
ok('and no further than the last place', names() === 'search-worker,billing-api,design-tokens*', names())
{
  const x = tab('billing-api').querySelector('.shut'),
    r = x.getBoundingClientRect()
  point(x, 'pointerdown', r.left + 5, r.top + 5)
  point(x, 'pointermove', r.left + 60, r.top + 5)
  ok('the cross is not for dragging', !D().querySelector('.moving'))
  point(x, 'pointerup', r.left + 60, r.top + 5)
  await press(x, 500)
  ok('and still closes it', names() === 'search-worker,design-tokens*', names())
}
fit('after all of that')
