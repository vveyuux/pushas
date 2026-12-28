const how = () => $('.fetches .how'),
  asked = () => F.calls.filter((c) => c[0] === 'fetch'),
  at = (n) =>
    asked()
      .slice(n)
      .map((c) => c[1].paths),
  k = (n) => row(n).querySelector('.next .key')
ok('off at first', !how().classList.contains('lit') && !asked().length)
await z(700)
ok('and it stays quiet', !asked().length)
F.skew = 36e5
await z(700)
ok('also after an hour', !asked().length)
F.net = 60
W.news = { [C + 'search-worker']: 4 }
W.unfetched = {}
await menu($('.fetches .trigger'), 2)
await z(200)
ok('says what it does now', toasts().length === 1 && /15/.test(toasts()[0]) && how().classList.contains('lit'), toasts())
await z(1500)
const n = asked().length
ok('one after the other', n > 2 && at(0).every((p) => p.length === 1) && new Set(at(0).map((p) => p[0])).size === n, at(0))
ok('the row has the news', /pull/.test(k('search-worker').className))
ok('without a word', toasts().length === 1, toasts())
F.skew += 14 * 6e4
await z(700)
ok('not before its time', asked().length === n, asked().length)
W.unfetched = { [C + 'search-worker']: '[key] github.com does not know the key.' }
F.skew += 2 * 6e4
await z(1800)
const m = asked().length
ok('again after 15 minutes', m === 2 * n, [n, m])
const bad = () =>
  $$('.toast')
    .filter((t) => /github/.test(t.innerText))
    .map((t) => t.innerText)
ok('still without a word', !bad().length, toasts())
W.unfetched = { [C + 'billing-api']: "[network] Can't reach github.com." }
F.skew += 16 * 6e4
await z(1800)
const q = asked().length
ok('it leaves a host alone that is away', q > m && q < m + n - 1 && !bad().length, at(m))
W.unfetched = {}
F.skew += 16 * 6e4
await z(1800)
const l = asked().length
ok('it knocks no more where it was sent away', !at(q).some((p) => p[0] === C + 'search-worker') && l === q + n - 1, at(q))
await clear()
F.net = 700
F.skew += 16 * 6e4
for (let i = 0; i < 60 && at(l).at(-1)?.[0] !== C + 'design-tokens'; i++) await z(60)
const p = count('pull')
k('design-tokens').click()
await z(150)
ok('nothing in the way, and a key waits its turn', k('design-tokens').classList.contains('on') && !$('.fetches .key').disabled && count('pull') === p, [
  count('pull'),
  p,
])
await z(1500)
ok('then it pulls', count('pull') === p + 1 && toasts().length === 1, toasts())
F.net = 60
await z(1500)
await clear()
await menu($('.fetches .trigger'), 0)
await z(300)
ok('off again', !how().classList.contains('lit') && toasts().length === 1, toasts())
const o = asked().length
F.skew += 9e6
await z(900)
ok('and quiet', asked().length === o)
ok('remembers it', localStorage.getItem('every') === '')
{
  const box = $('main header').getBoundingClientRect()
  ok(
    'nothing sticks out',
    [...$$('main header *')].every((e) => !e.offsetParent || e.getBoundingClientRect().right <= box.right + 1),
  )
}
