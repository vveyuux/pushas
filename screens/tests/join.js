const begin = async (p) => {
  F.pick = C + p
  F.project = [F.pick]
  await dock(0)
}
await begin('coffee-shop')
ok('two ways', vis([...D().querySelectorAll('.from label')]).length === 2)
await seg(1)
ok('needs an account', main().disabled)
await acc('Work')
ok('guesses the link', D().querySelector('input.field').value === 'github.com/ann-acme/coffee-shop', D().querySelector('input.field').value)
fits('ask')
type(D().querySelector('input.field'), 'git clone https://github.com/acme/coffee.git')
await send(1500)
ok('joins', JSON.stringify(last('join')) === JSON.stringify({ path: C + 'coffee-shop', account: 'work', link: 'github.com/acme/coffee' }), last('join'))
ok('starts nothing itself', !count('begin') && !count('push'))
ok(
  'tells what came',
  D().querySelectorAll('.news li').length === 3 && !!D().querySelector('.commit') && D().querySelectorAll('.trail.on').length === 2,
  D().innerText,
)
fits('joined')
await send(500)
ok('done closes it', !D())
ok(
  'no push left in the row',
  !more('coffee-shop').length,
  more('coffee-shop').map((e) => e.innerText),
)
F.joined = { how: 'mixed', came: 1, both: ['README.md'], ahead: 4, left: [] }
await begin('ideas')
await seg(1)
await acc('Personal')
await send(1500)
ok('offers the push', num() === '4')
await send(1200)
ok('pushes', last('push')?.path === C + 'ideas' && !D().querySelector('.news'))
fits('done')
await close()
F.joined = { how: 'apart', came: 2, both: ['menu.md'], ahead: 1, left: [] }
await begin('apart')
await seg(1)
await acc('Personal')
await send(1500)
ok('both changed it', /menu\.md/.test(D().innerText) && !D().querySelector('.news') && !/\d/.test(main().innerText))
fits('apart')
await send(1300)
ok('and it is resolved here', last('pull')?.path === C + 'apart' && last('pull').stay === true && !D()?.querySelector('input.field'), last('pull'))
if (D()) await close()
await begin('empty')
await seg(1)
await acc('Personal')
F.fail.join = ['[empty] annlee/empty is still empty, so there is nothing to connect. Push this folder to it.']
await send(1200)
ok(
  'an empty repo goes the other way',
  D().querySelector('.toggle')?.getAttribute('aria-checked') === 'true' && /annlee\/empty/.test(D().innerText) && !D().querySelector('.error'),
  D().innerText,
)
await send(1200)
ok('one press later it has a commit', last('begin').commit === true && D().querySelector('input.field').value === 'github.com/annlee/empty')
F.fail.publish = ['[taken] annlee/empty already has files in it. Connect this folder to it instead.']
await send(1300)
ok(
  'a full repo goes back',
  D().querySelectorAll('.number').length === 0 && /annlee\/empty/.test(D().querySelector('p').innerText) && !D().querySelector('.error'),
  D().innerText,
)
await close()
await begin('locked')
await seg(1)
await acc('Work')
F.fail.join = ["[access] Work can't see ann-acme/locked. Check the link, or choose an account that can."]
F.able = ['home']
await send(1300)
const act = D().querySelector('.error button')
ok('another account can', /Personal/.test(act?.innerText), D().querySelector('.error')?.innerText)
fits('error')
const seen = act.getBoundingClientRect()
ok('in sight', seen.bottom <= innerHeight && seen.top > 0, [seen.top, seen.bottom])
F.joined = { how: 'files', came: 3, both: [], ahead: 0, left: [] }
act.click()
await z(1500)
ok('and does it', last('join').account === 'home' && !!D().querySelector('.news'), last('join'))
await close()
F.first = { ...F.fresh }
await begin('later')
await acc('Work')
await send(1000)
ok('git without a commit', last('begin').commit === false && !D().querySelector('.commit'))
fits('ready')
await send(800)
ok('goes on to the push', D().querySelectorAll('.number').length === 3)
fits('push')
await send(1300)
ok(
  'commits and pushes',
  last('publish').commit === true && last('publish').link === 'github.com/ann-acme/later' && !!D().querySelector('.host.on'),
  last('publish'),
)
await close()
