// Only some folders of a big repo on this computer, and the older commits of a clone that has only the newest.
await openRepo('billing-api')
const say = (w) => __th?.[w] ?? w,
  tools = () => [...D().querySelectorAll('.keys .trigger')].at(-1),
  li = (n) => [...D().querySelectorAll('li')].find((e) => e.querySelector('strong')?.innerText === n),
  box = (n) => li(n).querySelector('input'),
  lights = () => D().querySelectorAll('.lights .on').length,
  keep = () => D().querySelector('footer .main')
await menu(tools(), say('Folders on this computer…'))
await z(500)
ok('all of them are here', D().querySelectorAll('li').length === 4 && [...D().querySelectorAll('li input')].every((e) => e.checked) && lights() === 32, [D().innerText, lights()])
fit('folders')
await press(li('src').querySelector('button'), 300)
await press(box('cart'), 200)
ok('one goes out, and the others in there stay', !box('cart').checked && box('lib').checked && box('src').indeterminate && !box('src').checked && lights() < 32, lights())
for (const n of ['docs', 'public', 'vendor', 'lib', 'pages']) await press(box(n), 80)
ok('nothing chosen can not be', keep().disabled)
await press(box('pages'), 300)
fit('some folders')
await press(keep(), 900)
ok('keeps those', acted().act === 'only' && acted().folders.join() === 'src/pages' && toasts().length === 1 && !!act(), acted())
await menu(tools(), say('Folders on this computer…'))
await z(500)
ok('opens where they are', !!li('pages') && box('pages').checked && box('src').indeterminate && !box('docs').checked, D().innerText)
await press(D().querySelector('footer .all'), 300)
ok('all again', lights() === 32 && !D().querySelector('footer .all'))
await press(keep(), 900)
ok('is no choice at all', acted().act === 'only' && acted().folders === null, acted())
await clear()
await press(D().querySelectorAll('.bar input')[1], 1200)
ok('says nothing about older commits', !D().querySelector('.end.short'))
W.refs.short = true
await z(1900)
const list = D().querySelector('.history .list')
list.scrollTop = 1e6
await z(300)
ok('says that the older ones never came', !!D().querySelector('.end.short button'), D().querySelector('.history .list').innerText.slice(-80))
await press(D().querySelector('.end.short button'), 1200)
ok('and gets them', count('unshallow') === 1 && !D().querySelector('.end.short') && toasts().length === 1, toasts())
