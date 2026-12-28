const k = (n) => row(n).querySelector('.next .key')
ok(
  'what to do next',
  /fix/.test(k('billing-api').className) &&
    /push/.test(k('search-worker').className) &&
    /pull/.test(k('design-tokens').className) &&
    /3/.test(k('search-worker').getAttribute('aria-label')),
  [k('billing-api')?.className, k('search-worker')?.className],
)
F.net = 500
k('search-worker').click()
await z(200)
ok('stays down while it works', k('search-worker').classList.contains('on') && k('search-worker').disabled)
await z(900)
ok('pushed', count('push') === 1 && /fetch/.test(k('search-worker').className) && toasts().length === 1, toasts())
await clear()
F.net = 150
k('design-tokens').click()
await z(800)
ok('pulled', count('pull') === 1 && !/pull/.test(k('design-tokens').className), toasts())
await clear()
k('search-worker').click()
await z(800)
ok('fetches one', last('fetch').paths.length === 1 && toasts().length === 1, last('fetch'))
await clear()
W.news = { [C + 'search-worker']: 4 }
await press($('.fetches .key'), 1200)
ok('fetches all', last('fetch').paths.length > 2 && /pull/.test(k('search-worker').className) && toasts().length === 1, [last('fetch'), toasts()])
await clear()
W.news = {}
W.unfetched = { [C + 'search-worker']: "[network] Can't reach github.com. Check your connection, then try again." }
await press($('.fetches .key'), 1200)
ok('names the one that failed', /search-worker/.test(toasts()[0]) && !!act(), toasts())
W.unfetched = {}
const n = count('fetch')
await press(act(), 1200)
ok('tries again', count('fetch') === n + 1 && !act(), toasts())
await clear()
await openRepo('search-worker')
ok('the name opens what changed', D().querySelectorAll('.bar input')[0].checked)
F.net = 100
await press(D().querySelector('.keys .pull'), 900)
ok(
  'pulls in the window',
  count('pull') === 2,
  F.calls.map((c) => c[0]),
)
await clear()
F.change[C + 'search-worker'] = { ahead: 2 }
await back(700)
await press(D().querySelector('.keys .push'), 900)
ok('pushes in the window', count('push') === 2)
ok('and says so on top of it', !!D().querySelector('.toast'))
await clear()
F.fail.push = ['[behind] github.com has newer commits than you. Pull them first, then push.']
await press(D().querySelector('.keys .push'), 900)
ok('a way on', !!act(), toasts())
await press(act(), 1200)
ok(
  'and it pulls',
  count('pull') === 3,
  F.calls.map((c) => c[0]),
)
await clear()
const kinds = [
  ["[network] Can't reach github.com."],
  ['[halfway] Something is going on.'],
  ['[marks] a.ts still has marks.'],
  ['[dirty] a.ts would be overwritten.'],
]
for (const [e] of kinds) {
  W.fail = [e]
  ref('feature/refunds')
    .querySelector('.ref')
    .dispatchEvent(new MouseEvent('dblclick', { bubbles: true }))
  await z(700)
  ok('a way on from ' + e.slice(0, 9), !!act(), toasts())
  await clear()
}
await press(D().querySelector('.keys .edit'))
ok('opens the editor', count('edit') === 1)
{
  const f = D().querySelector('.keys .folder')
  f ? await press(f) : await menu(D().querySelector('.keys > div > .trigger'), T0.show)
}
ok(
  'shows the folder',
  F.calls.some((c) => /reveal/.test(c[0])),
)
await press(D().querySelector('.strip .home'), 600)
ok('closes', !D())
