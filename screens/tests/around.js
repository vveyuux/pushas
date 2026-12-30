const { repos } = await __TAURI_INTERNALS__.invoke('load'),
  other = repos.find((r) => r.name !== 'billing-api' && r.account && !r.problem),
  aside = async () => {
    const b = D().querySelector('.bar .branch')
    if (!b.disabled && b.getAttribute('aria-expanded') !== 'true') await press(b, 450)
  },
  small = (icon, n = 0) => D().querySelectorAll('.refs .head .' + icon)[n],
  group = (i) => [...D().querySelectorAll('.refs .head')].at(i)
await openRepo('billing-api')
const how = () => D().querySelector('.duo .trigger')
await menu(how(), 1)
ok('without a pull', count('pull') === 0 && !$('.list[popover]:popover-open'), count('pull'))
ok('a pull can rebase', acted().act === 'pulls' && acted().rebase === true && toasts().length === 1, acted())
how().click()
await z(350)
ok('and it says which one it is', $('[popover]:not(dialog):popover-open [aria-selected=true]')?.id.endsWith('-1'))
await hold({ key: 'Escape' })
await clear()
await aside()
const light = () => getComputedStyle(small('sweep').querySelector('.light')).opacity,
  said = small('sweep').title
ok('a light when branches went on the host', light() === '1', light())
W.none = true
await press(small('sweep'), 500)
ok('nothing to clean up', toasts().length === 1 && !D().querySelector('.row .box'), toasts())
ok('and it goes out once you looked', light() === '0' && small('sweep').title !== said, [light(), said])
W.refs.branches[1].gone = true
await z(2100)
ok('until the next one', light() === '1', light())
await clear()
W.none = false
await press(small('sweep'), 700)
const rows = () => [...D().querySelectorAll('.row')],
  on = () =>
    rows()
      .filter((r) => r.getAttribute('aria-checked') === 'true')
      .map((r) => r.querySelector('strong').innerText),
  main = () => D().querySelector('footer .button:last-child')
ok('takes those that lose nothing', on().join() === 'fix/late-bank,feature/exports-as-one-file,fix/typo' && rows().length === 6 && rows().at(-1).disabled, on())
fit('clean')
await press(
  rows().find((r) => r.innerText.includes('new-font')),
  300,
)
ok('warns about commits that are nowhere else', main().classList.contains('danger') && !!D().querySelector('footer .bad').innerText)
await press(
  rows().find((r) => r.innerText.includes('new-font')),
  300,
)
ok('and not without it', !main().classList.contains('danger') && !D().querySelector('footer .bad').innerText)
await press(main(), 1100)
ok('they go', acted().act === 'drop-branches' && acted().names.length === 3 && !D().querySelector('.row .box') && toasts().length === 1, acted())
await press(act(), 600)
ok('and come back', acted().act === 'keep-branches', acted())
await clear()
await press(group(-1).querySelector('.add'), 600)
ok('asks for a branch', D().querySelectorAll('input.field').length === 2)
fit('worktree')
type(D().querySelector('input'), 'feature/pay later')
await z(100)
await press(D().querySelector('.toggle'), 200)
D().querySelector('form').requestSubmit()
await z(900)
ok(
  'makes a folder next to it',
  acted().act === 'tree' &&
    acted().path.endsWith('/billing-api-feature-pay-later') &&
    acted().branch === 'feature/pay-later' &&
    acted().at === 'HEAD' &&
    !D().querySelector('form'),
  acted(),
)
ok(
  'shows both',
  (W.refs.trees.length === 2 && !!ref('billing-api-feature-pay-later')) ||
    [...D().querySelectorAll('.refs li')].some((l) => l.innerText.includes('billing-api-feature-pay-later')),
)
await clear()
const row2 = (n) => [...D().querySelectorAll('.refs li')].find((l) => l.innerText.includes(n))
F.say = false
await menu(row2('billing-api-feature-pay-later').querySelector('.trigger'), -1)
ok('asks before the folder goes', !acts('drop-tree') && /billing-api-feature-pay-later/.test(F.asked.at(-1)), F.asked.at(-1))
F.say = true
await menu(row2('billing-api-feature-pay-later').querySelector('.trigger'), -1)
ok('then it does', acts('drop-tree') === 1 && !row2('billing-api-feature-pay-later'), acted())
await press(act(), 600)
ok('and comes back', acted().act === 'tree' && !acted().at, acted())
await clear()
W.refs.branches[1].elsewhere = true
W.refs.trees = [W.tree('/x/billing-api', 'main', { main: true, here: true }), W.tree(other.path, 'feature/refunds')]
W.refs.modules = [
  ['themes/plain', 'same'],
  ['vendor/bank-sdk', 'other'],
  ['vendor/fonts', 'missing'],
].map(([path, state]) => ({ path, id: 'c'.repeat(40), state }))
await z(2000)
ok('a sign for what isn’t right', D().querySelectorAll('.refs .off').length === 2)
fit('modules')
await menu(row2('fonts').querySelector('.trigger'), 0)
ok('gets one', last('modules')?.only === 'vendor/fonts', last('modules'))
await z(500)
ok('then it is fine', D().querySelectorAll('.refs .off').length === 1)
await clear()
await press(group(-1).querySelector('.pull'), 900)
ok('gets all', last('modules') && !last('modules').only && !D().querySelector('.refs .off'), last('modules'))
await clear()
{
  const li = row2(other.path.split('/').at(-1)),
    q = li.getBoundingClientRect()
  li.querySelector('.ref').dispatchEvent(new MouseEvent('click', { bubbles: true, clientX: q.left + 40, clientY: q.top + 9 }))
  await z(500)
  const m = $('.list[popover]:popover-open')?.getBoundingClientRect()
  ok('a click on a folder opens its menu there', m && Math.abs(m.left - q.left - 40) < 3, m && [m.left, q.left])
}
$('[popover]:not(dialog):popover-open [role=option]').click()
await z(1300)
ok('goes into the other folder', $$('dialog[open]:not([data-leaving])').length === 1 && D().querySelector('h2').innerText === other.name, [
  $$('dialog[open]').length,
  D()?.querySelector('h2').innerText,
  other.name,
])
