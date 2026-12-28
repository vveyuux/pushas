await dock(0)
ok('opens', !!D() && num() === '6', D()?.innerText)
fits('level 1')
ok('five things in it', D().querySelectorAll('.card').length === 5)
D().querySelector('button.paper').click()
await z(250)
ok('one less', num() === '5', num())
D().querySelector('[data-path$=client-work]').click()
await z(900)
ok('goes in', D().querySelectorAll('.where nav button').length === 2 && D().querySelectorAll('button.paper').length === 3)
fits('level 2')
ok(
  'the first thing has the focus',
  document.activeElement?.closest('.grid') && document.activeElement === D().querySelector('.grid button'),
  document.activeElement?.className,
)
ok('counts what is in here', num() === '3', num())
D().querySelectorAll('button.paper')[1].click()
await z(200)
ok('one less in here', num() === '2', num())
D().querySelector('.folder').click()
await z(900)
ok('goes in again', D().querySelectorAll('.where nav button').length === 3)
fits('level 3')
ok('git can start here', /brand-assets/.test(main().innerText) && D().querySelectorAll('footer .button').length === 2, D().querySelector('footer').innerText)
D().querySelectorAll('.where nav button')[1].click()
await z(500)
ok(
  'back by name',
  D().querySelectorAll('.where nav button').length === 2 && document.activeElement?.dataset.path?.endsWith('brand-assets') && num() === '2',
  num(),
)
document.activeElement.dispatchEvent(new KeyboardEvent('keydown', { key: 'Backspace', bubbles: true, cancelable: true }))
await z(500)
ok('back by key', !D().querySelector('.where nav') && D().querySelector('[data-path$=client-work]') === document.activeElement && num() === '4', num())
const mark = D().querySelector('[data-path$=client-work]').parentElement.querySelector('.mark')
ok('half of it', mark.getAttribute('aria-pressed') === 'mixed')
mark.click()
await z(200)
ok('all of it', mark.getAttribute('aria-pressed') === 'true' && num() === '5')
mark.click()
await z(200)
ok('none of it', mark.getAttribute('aria-pressed') === 'false' && num() === '2')
ok('nothing left in two levels', D().querySelectorAll('.grid').length === 1)
main().click()
await z(900)
ok(
  'adds what is chosen',
  !D() && JSON.stringify(last('add_repos').paths) === JSON.stringify([C + 'side-projects/piano', C + 'side-projects/recipes']),
  last('add_repos'),
)
ok(
  'says so',
  toasts().some((t) => /2/.test(t)),
  toasts(),
)
await clear()
await dock(0)
D().querySelector('[data-path$=client-work]').click()
await z(900)
const was = F.mine.length
main().click()
await z(900)
ok(
  'adds only what is in here',
  last('add_repos').paths.length === 3 && last('add_repos').paths.every((p) => p.startsWith(C + 'client-work/')),
  last('add_repos'),
)
F.mine.length = was
F.calls.splice(
  F.calls.findLastIndex((c) => c[0] === 'add_repos'),
  1,
)
await clear()
await dock(0)
ok('knows what is listed', num() === '4' && D().querySelector('[data-path$=side-projects]').parentElement.querySelectorAll('.mark').length === 0, num())
D().querySelector('[data-path$=side-projects]').click()
await z(900)
ok('listed ones are off', D().querySelectorAll('button.paper:disabled').length === 2)
await close()
ok('escape closes it', !D())
F.pick = C + 'tea-shop'
F.repo = [F.pick]
await dock(0)
ok('one repo goes in at once', !D() && last('add_repos').paths[0] === C + 'tea-shop', last('add_repos'))
await clear()
await dock(0)
ok('and is there after that', !D() && toasts().length === 1 && count('add_repos') === 2, toasts())
await clear()
F.pick = C + 'billing-api/src'
F.inside = C + 'billing-api'
await dock(0)
ok('inside a listed repo', !D() && /billing-api/.test(toasts()[0]) && count('add_repos') === 2, toasts())
await clear()
F.inside = '/x/big'
await dock(0)
ok('inside another repo', !D() && last('add_repos').paths[0] === '/x/big', last('add_repos'))
await clear()
F.inside = null
F.pick = C + 'coffee-shop'
F.project = [F.pick]
await dock(0)
ok('a project starts git', !!D().querySelector('.toggle'))
D().querySelector('.body p .more').click()
await z(900)
ok('or a folder in it', !D().querySelector('.toggle') && D().querySelectorAll('.start').length === 2, D()?.innerText)
fits('bare')
D().querySelectorAll('.start')[0].click()
await z(900)
ok('git in that one', /public|src/.test(D().querySelector('h2').innerText), D().innerText)
await close()
F.fail.browse = ["Can't read /Users/ann/code: Permission denied"]
await dock(0)
ok('an error is told', !D() && /Permission denied/.test(toasts()[0]), toasts())
await clear()
const over = { paths: [C + 'client-work'], position: { x: 1, y: 1 } }
F.emit('tauri://drag-enter', over)
await z(400)
ok('a folder over it', !!$('.drop'))
F.emit('tauri://drag-leave', {})
await z(400)
ok('and away', !$('.drop'))
F.emit('tauri://drag-enter', over)
F.emit('tauri://drag-drop', { paths: [C + 'client-work', C + 'side-projects'], position: { x: 1, y: 1 } })
await z(1200)
ok('two dropped folders', !$('.drop') && D()?.querySelectorAll('.card').length === 2, D()?.innerText)
F.emit('tauri://drag-enter', over)
await z(300)
ok('not over a window', !$('.drop'))
F.emit('tauri://drag-drop', over)
await z(600)
ok('and it stays', D()?.querySelectorAll('.card').length === 2)
await close()
