localStorage.removeItem('folders')
W.work.changed.push({ path: 'logs/debug.log', kind: '?', from: null, repo: false })
await openRepo('billing-api')
const clickOn = async (n, o = {}) => {
    file(n).dispatchEvent(new MouseEvent('click', { bubbles: true, ...o }))
    await z(300)
  },
  tray = () => D().querySelector('.tray.up'),
  sel = () => D().querySelectorAll('.file[aria-selected=true]').length,
  right = async (e) => {
    e.scrollIntoView({ block: 'nearest' })
    await z(150)
    const b = e.getBoundingClientRect()
    e.dispatchEvent(new MouseEvent('contextmenu', { bubbles: true, cancelable: true, clientX: b.left + 40, clientY: b.top + 14 }))
    await z(450)
    return $$('[popover]:not(dialog):popover-open [role=option]')
  }
await clickOn('App.svelte')
await shut()
ok('one is no group', !tray() && sel() === 1)
await clickOn('old-prices', { metaKey: true })
await shut()
ok('two of them', !!tray() && sel() === 2 && /2/.test(tray().querySelector('.screen').getAttribute('aria-label')), sel())
fit('two')
await press(tray().querySelector('.add'), 500)
ok('stages both', acted().act === 'stage' && acted().files.length === 2, acted())
ok('and still has them', /2/.test(tray()?.querySelector('.screen').getAttribute('aria-label')) && !!tray().querySelector('.less'), sel())
await press(tray().querySelector('.less'), 500)
ok('and out again', acted().act === 'unstage' && acted().files.length === 2, acted())
await clickOn('App.svelte')
await shut()
await clickOn('PaymentMethod', { shiftKey: true })
await shut()
const n = sel()
ok('all from here to there', n >= 2, n)
D().querySelector('.list').focus()
await hold({ key: 'ArrowUp', shiftKey: true }, 200)
ok('one less by key', sel() === n - 1, sel())
await hold({ key: 'Escape' }, 200)
ok('escape leaves one', !tray() && sel() === 1 && !!D().querySelector('.changes'))
await hold({ key: 'a', metaKey: true }, 250)
ok('all of the list', sel() >= 5 && !!tray(), sel())
await press(tray().querySelector('.close'), 250)
await clickOn('App.svelte')
await shut()
await clickOn('old-prices', { metaKey: true })
await press(tray().querySelector('.stash'), 600)
ok('stash asks for a message', /2/.test(D().querySelector('h2').innerText), D().querySelector('h2')?.innerText)
D().querySelector('form').requestSubmit()
await z(900)
ok('only those go', acted().act === 'stash' && acted().files.length === 2 && !!file('logo.png') && !file('App.svelte'), acted())
await clear()
D().querySelector('.list').focus()
{
  const o = await right(file('debug.log'))
  ok(
    'a right click has it all',
    o.length >= 5,
    o.map((e) => e.innerText.trim()),
  )
  const b = $('.list[popover]:popover-open').getBoundingClientRect(),
    f = file('debug.log').getBoundingClientRect()
  ok('at the pointer', Math.abs(b.left - f.left - 40) < 2 || b.right > innerWidth - 12, [b.left, f.left])
  o.at(-2).click()
  await z(700)
  ok('ignores a kind', acted().act === 'ignore' && acted().what[0].kind === 'log' && acted().untrack === false && !file('debug.log') && !!act(), acted())
  ok('the list has the focus again', document.activeElement === D().querySelector('.list'))
  await press(act(), 600)
  ok('and brings it back', acted().act === 'heed', acted())
  await clear()
}
{
  F.say = false
  const o = await right(file('PaymentMethod'))
  o.at(-4).click()
  await z(500)
  ok('asks about one git has', /PaymentMethod/.test(F.asked.at(-1)) && acts('ignore') === 1, F.asked.at(-1))
  F.say = true
  const o2 = await right(file('PaymentMethod'))
  o2.at(-3).click()
  await z(600)
  ok('then takes the folder out', acted().what[0].folder === 'src/pages/checkout' && acted().untrack === true, acted())
  await clear()
}
await press(by(T0.folder), 500)
const fo = () => [...D().querySelectorAll('.file.folder')]
ok(
  'by folder',
  fo().length >= 3 && localStorage.getItem('folders') === 'true',
  fo().map((e) => e.innerText),
)
fit('folders')
const f = fo().find((e) => e.title === 'src/cart'),
  k = lab().length
await press(f.querySelector('.fold'), 400)
ok('folds one', f.querySelector('.fold').getAttribute('aria-expanded') === 'false' && D().querySelectorAll('.file:not(.folder)').length < k)
await press(
  fo()
    .find((e) => e.title === 'src/cart')
    .querySelector('.less'),
  500,
)
ok('takes a folder out', acted().act === 'unstage' && acted().files.length === 2, acted())
{
  const o = await right(fo()[0])
  ok(
    'a menu for a folder',
    o.length >= 3,
    o.map((e) => e.innerText.trim()),
  )
  await hold({ key: 'Escape' }, 300)
}
await press(by(T0.onelist), 500)
ok('and back', !fo().length)
