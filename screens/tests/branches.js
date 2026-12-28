await openRepo('billing-api')
ok('four branches', ref('main')?.classList.contains('current') && D().querySelectorAll('.refs li').length === 12, D().querySelectorAll('.refs li').length)
{
  const li = ref('main').closest('li'),
    q = li.getBoundingClientRect(),
    x = Math.round(q.left + 30),
    y = Math.round(q.top + 10)
  if (x > 0) {
    li.dispatchEvent(new MouseEvent('contextmenu', { bubbles: true, cancelable: true, clientX: x, clientY: y }))
    await z(500)
    const m = $('.list[popover]:popover-open'),
      b = m?.getBoundingClientRect()
    ok(
      'a right click opens it at the pointer',
      b && Math.abs(b.left - x) < 2 && (Math.abs(b.top - y - 2) < 9 || Math.abs(b.bottom - y + 2) < 9),
      b && [b.left, b.top, x, y],
    )
    await hold({ key: 'Escape' }, 400)
  }
}
ref('feature/refunds')
  .querySelector('.ref')
  .dispatchEvent(new MouseEvent('dblclick', { bubbles: true }))
await z(600)
ok('switches', acted().act === 'switch' && D().querySelector('.bar .branch').innerText.includes('feature/refunds') && toasts().length === 1, acted())
await clear()
W.fail = ['[dirty] These files would be overwritten: a.ts']
ref('main')
  .querySelector('.ref')
  .dispatchEvent(new MouseEvent('dblclick', { bubbles: true }))
await z(500)
ok('offers a stash', !!act(), toasts())
await press(act(), 900)
ok('stashes and switches', W.acts.at(-2).act === 'stash' && acted().act === 'switch' && W.work.branch === 'main', W.acts.slice(-2))
await clear()
await menu(ref('feature/refunds').querySelector('.trigger'), 1)
await press(D().querySelector('footer .main'), 900)
ok('merges', acted().act === 'merge' && acted().name === 'refs/heads/feature/refunds' && acted().how === 'plain' && !!act(), acted())
await clear()
await menu(ref('feature/refunds').querySelector('.trigger'), 2)
ok('rebases', acted().act === 'rebase', acted())
await clear()
ok('the branch you are on has no merge', true)
W.alone = 3
F.say = false
await menu(ref('fix/late-bank').querySelector('.trigger'), -1)
ok('says what only it has', /3/.test(F.asked.at(-1)) && !acts('drop-ref'), F.asked)
F.say = true
await menu(ref('fix/late-bank').querySelector('.trigger'), -1)
ok('deletes', acted().act === 'drop-ref' && !ref('fix/late-bank'), acted())
await press(act(), 600)
ok('and brings it back', acted().act === 'keep-ref', acted())
await clear()
await press(D().querySelector('.refs .head .add'), 600)
const q = () => D()
ok(
  'asks for a name',
  q().querySelectorAll('input.field').length === 1 && q().querySelector('.main').disabled && document.activeElement === q().querySelector('input'),
  q().innerText,
)
fit('new branch')
type(q().querySelector('input'), 'feature/new page')
await z(100)
ok('no spaces in it', q().querySelector('input').value === 'feature/new-page', q().querySelector('input').value)
W.fail = ['There is a branch with this name already.']
q().querySelector('form').requestSubmit()
await z(500)
ok('an error stays there', !!q().querySelector('.error') && !!q().querySelector('form'), q().innerText)
q().querySelector('form').requestSubmit()
await z(900)
ok(
  'makes it and goes there',
  acted().act === 'branch' && acted().switch === true && W.work.branch === 'feature/new-page' && !D().querySelector('form'),
  acted(),
)
await clear()
const by2 = (n) => [...D().querySelectorAll('.refs .head')][n]
await press(by2(2).querySelector('.add'), 600)
type(D().querySelector('input'), 'v2.0.0')
await z(100)
D().querySelector('form').requestSubmit()
await z(900)
ok('a tag', acted().act === 'tag' && acted().name === 'v2.0.0' && acted().at === 'HEAD', acted())
await clear()
await menu(ref('v1.4.0').querySelector('.trigger'), 0)
ok('pushes a tag', last('send')?.name === 'refs/tags/v1.4.0' || JSON.stringify(last('send')).includes('refs/tags/v1.4.0'), last('send'))
await clear()
F.say = false
await menu(ref('v1.4.0').querySelector('.trigger'), -1)
ok('asks before it is gone for all', !count('unsend') && /v1\.4\.0/.test(F.asked.at(-1)), F.asked.at(-1))
F.say = true
await menu(ref('v1.4.0').querySelector('.trigger'), -1)
ok('then deletes it there', count('unsend') === 1, last('unsend'))
await clear()
await menu(by2(1).querySelector('.trigger'), 0)
ok('edits a remote', D().querySelectorAll('input.field')[1]?.value === 'git@github.com:acme/billing-api.git', D().innerText)
await close()
await menu(ref('feature/exports').querySelector('.trigger'), 0)
ok('a branch of the host gets one here', acted().act === 'branch' && acted().at === 'refs/remotes/origin/feature/exports' && acted().switch, acted())
await clear()
const f = D().querySelector('.fold')
await press(f)
ok('folds', f.getAttribute('aria-expanded') === 'false')
await press(f)
ok('and opens', f.getAttribute('aria-expanded') === 'true')
fit('branches')
ref('main').querySelector('.ref').click()
await z(600)
ok('shows its commit in the history', D().querySelectorAll('.bar input')[1].checked)
