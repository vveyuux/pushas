// The list glides when it changes: what stays goes to its new place, what goes fades where it was, what comes fades in.
const strip = (n) => $$('.shelf .line .sticker').find((e) => e.querySelector('span').textContent.trim() === n),
  field = $('header .field'),
  // Where each row is that you can see, and how solid.
  look = () => Object.fromEntries($$('.list .item').filter((e) => e.getBoundingClientRect().height).map((e) => [e.dataset.path.split('/').at(-1), { y: e.getBoundingClientRect().top, o: +getComputedStyle(e).opacity, off: e.hidden }])),
  way = (seen, n, what) => seen.filter((f) => f[n]).map((f) => f[n][what]),
  steps = (all) => Math.max(0, ...all.map((x, i) => (i ? Math.abs(x - all[i - 1]) : 0))),
  clean = () => !$('.list [data-goes], .list[data-goes]') && $$('.list .item').every((e) => !e.style.width && !e.getAnimations().some((a) => a.playState !== 'finished' && !a.transitionProperty)) && Object.values(look()).every((r) => r.o === 1 && !r.off)
// In a narrow window the accounts are over it, and most rows are out of sight: those just change.
const wide = innerWidth > 820
ok('it lies still', clean())
if (wide) {
  const seen = await film(() => strip('client').click(), 700, look),
    goes = 'design-tokens',
    stays = 'landing-page',
    y = way(seen, stays, 'y')
  ok('what stays glides up', between(y) && steps(y) < Math.abs(y[0] - y.at(-1)) * 0.45, y)
  ok('what goes fades', between([...way(seen, goes, 'o'), 0]) && !seen.at(-1)[goes], way(seen, goes, 'o'))
  ok('right where it was', steps(way(seen, goes, 'y')) < 3 && Math.abs(way(seen, goes, 'y').at(-1) - way(seen, goes, 'y')[0]) < 4, way(seen, goes, 'y'))
  ok('and is not there for the keyboard', seen.slice(1).every((f) => !f[goes] || f[goes].off))
  ok('and the first one never moves', new Set(way(seen, 'billing-api', 'y')).size === 1, way(seen, 'billing-api', 'y'))
  ok('nothing is left over', clean())
}
if (wide) {
  const seen = await film(() => strip('client').click(), 800, look),
    o = way(seen, 'design-tokens', 'o')
  ok('what comes back fades in', o[0] < 0.1 && between(o) && o.at(-1) === 1, o)
  ok('and what is there makes room bit by bit', between(way(seen, 'landing-page', 'y')), way(seen, 'landing-page', 'y'))
  ok('all are back, solid', clean() && Object.keys(look()).length === $$('.list .item').length)
}
{
  const seen = await film(() => type(field, 'land'), 700, look)
  ok('so it does when you type', (!wide || between(way(seen, 'landing-page', 'y'))) && between([...way(seen, 'billing-api', 'o'), 0]) && Object.keys(look()).join() === 'landing-page', way(seen, 'landing-page', 'y'))
  // Quicker than it glides.
  const quick = await film(
    async () => {
      for (const words of ['', 'l', 'la', 'e', '']) type(field, words), await z(70)
    },
    1300,
    look,
  )
  ok('and when you type quickly nothing jumps', steps(way(quick, 'landing-page', 'y')) < 190 && clean(), way(quick, 'landing-page', 'y'))
}
{
  const seen = await film(() => type(field, 'nothing at all'), 500, look)
  ok('the last ones fade too', between([...way(seen, 'billing-api', 'o'), 0]) && !Object.keys(look()).length && !!$('.blank'), way(seen, 'billing-api', 'o'))
  await press($('.blank .button'), 800)
  ok('and come back', clean() && !$('.blank') && !field.value)
}
{
  const box = getComputedStyle($('.cards')).overflowY === 'visible' ? $('.list') : $('.cards')
  box.scrollTop = 9999
  await z(200)
  await press(strip('backend'), 800)
  ok('it begins at the top', box.scrollTop === 0 && clean(), box.scrollTop)
  const well = $('.list'),
    high = await film(() => strip('backend').click(), 700, () => well.offsetHeight)
  ok('the well keeps its height, or glides to it', new Set(high).size === 1 || (between(high) && steps(high) < Math.abs(high[0] - high.at(-1)) * 0.45), high)
}
{
  // Another layout while they still move.
  strip('client').click()
  await z(60)
  $$('.switch input')[1].click()
  await z(60)
  strip('client').click()
  await z(60)
  $$('.switch input')[0].click()
  await z(900)
  ok('all at once, and it ends well', clean() && $$('.list .item').every((e) => !e.style.left), $$('.list .item').map((e) => e.style.cssText))
}
for (const i of [1, 2, 0]) {
  await press($$('.switch input')[i], 800)
  ok('layout ' + i + ' lies still', clean())
  await press(strip('client'), 700)
  await press(strip('client'), 800)
  ok('and after that too', clean())
}
{
  // Read again, and nothing is different.
  let moved = 0
  const animate = Element.prototype.animate
  Element.prototype.animate = function (...a) {
    if (this.matches('.item, .list')) moved++
    return animate.apply(this, a)
  }
  window.dispatchEvent(new Event('focus'))
  await z(700)
  Element.prototype.animate = animate
  ok('nothing moves when nothing changed', !moved, moved)
}
