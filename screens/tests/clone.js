await dock(1)
const field = () => D().querySelector('input.field')
ok('ready to type', document.activeElement === field() && main().disabled)
ok('any host will do', !/GitHub$/.test(D().querySelector('.stop:last-child').innerText.trim()) && /GitLab/.test(D().innerText), D().innerText)
type(field(), 'https://gitlab.com/team/web/shop')
await z(200)
ok('and the link says which', /GitLab/.test(D().querySelector('.stop:last-child').innerText) && /GitLab/.test(D().querySelector('.low').innerText), D().innerText)
type(field(), 'gh repo clone annlee/tea-shop')
await z(200)
ok(
  'knows who and where',
  /Personal/.test(D().querySelector('.tag').innerText) && D().querySelector('.path').innerText === C + 'tea-shop' && !main().disabled,
  D().innerText,
)
fits('ask')
type(field(), 'https://github.com/ann-acme/api/tree/main/src')
await z(200)
ok('and follows the link', /Work/.test(D().querySelector('.tag').innerText) && D().querySelector('.path').innerText === C + 'api', D().innerText)
await acc('Personal')
type(field(), 'https://github.com/ann-acme/tea-shop')
await z(200)
ok('a choice stays', /Personal/.test(D().querySelector('.tag').innerText))
const how = () => D().querySelectorAll('.row')[3]
await menu(how().querySelector('.trigger'), 1)
ok('says what stays behind', how().querySelector('.text span').innerText.length > 20 && how().querySelector('.trigger').getAttribute('aria-expanded') === 'false', how().innerText)
fits('how much')
F.pace = 300
D().querySelector('form').requestSubmit()
await z(1000)
ok('counts', !!D().querySelector('.share') && /MB/.test(D().querySelector('.far').innerText), D().innerText)
fits('busy')
D().dispatchEvent(new Event('cancel', { cancelable: true }))
await z(400)
ok('stays while it works', !!D()?.querySelector('.share'))
D().querySelector('footer .button').click()
await z(700)
ok('stops', count('stop_clone') === 1 && !D().querySelector('.share') && !D().querySelector('.error') && !main().disabled, D().innerText)
F.pace = 30
await send(1500)
ok(
  'clones',
  JSON.stringify(last('clone_repo')) === JSON.stringify({ link: 'github.com/ann-acme/tea-shop', account: 'home', to: C + 'tea-shop', much: 'lean' }),
  last('clone_repo'),
)
ok('lights all the way', !!D().querySelector('.commit') && D().querySelectorAll('.trail.on').length === 2 && !field())
fits('done')
D().querySelector('footer .button').click()
await z(300)
ok('shows it', /reveal/.test(F.calls.at(-1)[0]) && JSON.stringify(F.calls.at(-1)).includes('tea-shop'), F.calls.at(-1))
await send(500)
ok('closes', !D() && !!row('tea-shop'))
await dock(1)
type(field(), 'annlee/notes')
F.fail.clone_repo = ['[exists] There is a folder named notes already, with files in it.']
await send(700)
fits('exists')
D().querySelector('.error button').click()
await z(1000)
ok(
  'connects that folder',
  field().value === 'github.com/annlee/notes' && /Personal/.test(D().querySelector('.tag').innerText) && !main().disabled,
  D().innerText,
)
await close()
await dock(1)
type(field(), 'annlee/old')
F.fail.clone_repo = ['[there] There is a repo named old in that folder already.']
await send(700)
D().querySelector('.error button').click()
await z(900)
ok('lists that repo', !D() && last('add_repos').paths[0] === C + 'old', last('add_repos'))
await clear()
await dock(1)
type(field(), 'ann-acme/secret')
await z(100)
F.able = ['home']
F.whole = false
F.fail.clone_repo = ["[access] Work can't see ann-acme/secret. Check the link, or choose an account that can."]
await send(900)
ok('who can', /Personal/.test(D().querySelector('.error button')?.innerText), D().innerText)
D().querySelector('.error button').click()
await z(1500)
ok('clones as that one', last('clone_repo').account === 'home' && D().querySelectorAll('.body p').length === 2, D().innerText)
await close()
await dock(1)
type(field(), 'annlee/far')
F.pick = '/Volumes/Disk/work'
D().querySelectorAll('.row')[2].querySelector('button').click()
await z(300)
ok('goes where you say', D().querySelector('.path').innerText === '/Volumes/Disk/work/far')
type(field(), 'git clone -b feature/x https://github.com/annlee/far')
await z(100)
ok('a branch in the command', D().querySelector('.path').innerText === '/Volumes/Disk/work/far', D().querySelector('.path').innerText)
F.late = 900
F.able = ['home']
F.fail.clone_repo = ["[access] Personal can't see annlee/far."]
await send(300)
F.pace = 300
D().querySelector('form').requestSubmit()
await z(1300)
ok('an old answer leaves the new try alone', !!D().querySelector('.share') && !D().querySelector('.error'), D().innerText)
await z(1500)
ok('which gets there', !!D().querySelector('.commit'), D().innerText)
await close()
F.late = undefined
F.pace = 30
await dock(1)
type(field(), 'what is this')
await z(100)
ok('not a link', main().disabled)
await close()
F.accounts = () => []
await back(700)
await dock(1)
ok('first an account', !!D() && !D().querySelector('.path') && !!D().querySelector('form'), D()?.innerText.slice(0, 80))
F.accounts = undefined
const label = D().querySelector('input')
type(label, 'Work')
await send(1800)
ok('then the clone', !!D()?.querySelector('.path') || !!D()?.querySelector('.screen'), D()?.innerText.slice(0, 200))
if (D()) await close()
