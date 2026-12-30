const more = () => D().querySelector('.keys > div > .trigger'),
  box = () => D().querySelector('.tries')?.closest('.box'),
  lamps = (c) => D().querySelectorAll('.tries i' + c).length,
  rows = () => [...D().querySelectorAll('.commit-row,.row[data-id],.log .commit')]
await openRepo('billing-api')
await press(D().querySelectorAll('.bar input')[1], 900)
for (let i = 2; i < 9; i++) {
  const e = D().querySelectorAll('.history .list .row')[i]
  if (!e) break
  const q = e.getBoundingClientRect()
  e.dispatchEvent(new MouseEvent('contextmenu', { bubbles: true, cancelable: true, clientX: q.left + 60, clientY: q.top + 9 }))
  await z(450)
  const o = [...$$('[popover]:not(dialog):popover-open [role=option]')].find((x) => x.innerText.trim() === T0.worked)
  if (o) {
    o.click()
    await z(900)
    break
  }
  await hold({ key: 'Escape' }, 300)
}
ok('starts between the two', acted().act === 'bisect' && acted().bad === W.work.head && !!box(), acted())
fit('hunt')
ok('a lamp for each try', lamps('') === 4 && lamps('.now') === 1, lamps(''))
const b = (k) => box().querySelector('.' + k)
await press(b('good'), 900)
ok('says it works', acted().act === 'verdict' && acted().how === 'good' && lamps('.g') === 1, acted())
await press(b('bad'), 900)
ok('says it is broken', acted().how === 'bad' && lamps('.b') === 1)
await press(box().querySelector('.key.skip'), 900)
ok('skips one', acted().how === 'skip' && lamps('.s') === 1)
await press(b('good'), 900)
ok('finds it', !b('good') && /Round the total/.test(box().innerText) && /Bo Chan/.test(box().innerText), box().innerText)
fit('found')
await press(box().querySelector('.row .button'), 900)
ok('goes back', acted().act === 'abort' && W.work.branch === 'main' && !D().querySelector('.tries') && toasts().length === 1 && !F.asked.length, [
  acted(),
  F.asked,
])
await clear()
W.hunt('gss', 3, 0)
await z(1900)
ok('says when only skipped ones are left', !!box() && !b('good') && /3/.test(box().querySelector('strong').innerText))
W.work.halfway = null
W.work.branch = 'main'
await z(1900)
await menu(more(), T0.places)
const pl = () => [...D().querySelectorAll('.place')]
ok('every place', pl().length === 9 && D().querySelectorAll('.place.lost').length === 3, pl().length)
fit('places')
await press(D().querySelectorAll('.places header input')[1], 300)
ok('only the lost ones', pl().length === 3)
await press(pl()[0].querySelector('.key.branch'), 600)
ok('a branch from one', D().querySelectorAll('input.field').length === 1)
type(D().querySelector('input.field'), 'saved')
await z(100)
await press(D().querySelector('.toggle'), 200)
D().querySelector('form').requestSubmit()
await z(900)
ok('makes it there', acted().act === 'branch' && acted().at === W.places[2].id, acted())
await clear()
await menu(pl()[1].querySelector('.trigger'), 1)
ok('goes back to one', acted().act === 'return' && acted().id === W.places[3].id && toasts().length === 1, acted())
await press(act(), 600)
ok('and back again', acted().act === 'rewind')
await clear()
await press(pl()[0].querySelector('.says'), 900)
ok('shows what is different since', !!D().querySelector('.compare') && last('compare')?.from === W.places[2].id, last('compare'))
{
  const key = D().querySelector('.bar .key.terminal')
  key ? await press(key) : await menu(more(), T0.terminal)
}
ok('a terminal', count('terminal') === 1)
W.saveas = '/x/changes.patch'
const named = (words) => __th?.[words] ?? words
await menu(more(), named('Save the changes as a patch…'))
await z(300)
ok('saves a patch', last('save_patch')?.to === '/x/changes.patch' && !last('save_patch').ids.length && toasts().length === 1, last('save_patch'))
await clear()
W.pick = '/x/fix.patch'
await menu(more(), named('Take in a patch…'))
await z(300)
ok('takes one in', acted().act === 'receive' && acted().file === '/x/fix.patch' && !!act(), acted())
await clear()
W.work.no_lfs = true
W.work.staged = []
W.work.changed = [{ path: 'public/intro.mp4', kind: 'M', from: null, repo: false }]
await z(1900)
await press(D().querySelectorAll('.bar input')[0], 600)
ok('says that LFS is missing', !!D().querySelector('p.lfs button'))
fit('lfs')
ok('room to write', innerHeight < 700 || D().querySelector('textarea').offsetHeight > 50, D().querySelector('textarea').offsetHeight)
await press(file('intro.mp4'), 500)
ok('shows the sizes', /12 MB/.test(D().querySelector('.glass').innerText) && !!D().querySelector('.diff .lfs'), D().querySelector('.glass').innerText)
