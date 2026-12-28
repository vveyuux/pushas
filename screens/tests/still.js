// What stays keeps its place, and what comes or goes fades: nothing just pops up, is gone or jumps.
const x = (e) => e && Math.round(e.getBoundingClientRect().left),
  fades = (e) => () => e.isConnected && +getComputedStyle(e).opacity
const at = () => ['.fetches', '.switch', 'header .field'].map((s) => x($('main ' + s))).join()
const was = at()
await press($('aside article .pick'), 500)
if (innerWidth > 1000) ok('the keys of the list stay when you choose an account', at() === was, [was, at()])
await press($('aside article .pick'), 500)

{
  const high = () => $('main > header').offsetHeight,
    seen = [high()]
  await press($('.pill.appears'), 600)
  seen.push(high())
  await press($$('aside article .pick')[2], 600)
  seen.push(high())
  const wrong = $$('.dots button').find((b) => b.innerText.includes(__th?.['Wrong account'] ?? 'Wrong account'))
  await press(wrong, 600)
  seen.push(high())
  ok('the top of the list is as high in every view', new Set(seen).size === 1, seen)
  await press(wrong, 600)
}

await openRepo('billing-api')
const keys = () => [...D().querySelectorAll('.diff > header .key')].map(x).join()
await press(file('App.svelte'), 450)
const before = keys()
await press(file('App.svelte').querySelector('.add'), 450)
ok('the keys of a file stay when it goes to the other list', keys() === before && !!before, [before, keys()])
await shut()
const list = D().querySelector('.list'),
  wide = D().querySelector('.head.staged').offsetWidth
await press(by(T0.folder), 400)
{
  const folder = D().querySelector('.file.folder'),
    seen = await film(() => by(T0.onelist).click(), 400, fades(folder))
  ok('a folder fades away', between(seen.map(Number)), seen)
}
ok('the rows are as wide with a longer list', D().querySelector('.head.staged').offsetWidth === wide, [wide, D().querySelector('.head.staged').offsetWidth])
type(subj(), 'Add it')
await z(100)
{
  const staged = file('refund.ts'),
    other = file('logo.png'),
    seen = await film(() => go().click(), 900, () => [fades(staged)(), fades(other)()])
  ok('what is in the commit fades away', !staged.isConnected && between(seen.map((s) => Number(s[0]))), seen.map((s) => s[0]))
  ok('and the rest does not', seen.every((s) => s[1] === 1), seen.map((s) => s[1]))
}
await clear()
// Scrolling is no reason to fade.
W.work.changed = Array.from({ length: 900 }, (_, i) => ({ path: `src/f-${i}.ts`, kind: 'M', from: null, repo: false }))
await z(2100)
{
  const seen = await film(() => (list.scrollTop = 9000), 250, () => Math.min(...[...D().querySelectorAll('.file')].map((e) => +getComputedStyle(e).opacity)))
  ok('a row that scrolls into sight is there at once', seen.every((s) => s === 1), seen)
}

await press(D().querySelectorAll('.bar input')[1], 700)
await press(by(T0.tidy), 900)
{
  const card = D().querySelector('.tidy .card'),
    seen = await film(() => card.querySelector('.keys .join').click(), 400, fades(card))
  ok('a card fades into the one below', !card.isConnected && between(seen.map(Number)), seen)
  const next = D().querySelector('.tidy .card'),
    trash = x(next.querySelector('.keys .trash'))
  await press(next.querySelector('.keys .trash'), 400)
  ok('the way back is where you pressed', x(next.querySelector('.keys .undo')) === trash)
}

await press(D().querySelectorAll('.bar input')[0], 500)
if (innerWidth > 1000) {
  const long = Array.from(W.refs.branches),
    find = () => [...D().querySelectorAll('.refs li')].find((li) => li.innerText.includes('brand-new')),
    seen = await film(() => ((W.refs = { ...W.refs, branches: [...long, { ...long.at(-1), name: 'brand-new' }] }), by(T0.fetch).click()), 1500, () => find()?.offsetHeight ?? 0)
  ok('a new branch makes its room bit by bit', between(seen.map(Number)), seen)
}

// A slow first drawing takes nothing away from an animation.
while (D()) {
  D().dispatchEvent(new Event('cancel', { cancelable: true }))
  await z(500)
}
{
  const slow = (run) => () => {
      run()
      requestAnimationFrame(() => setTimeout(() => { for (const t = performance.now(); performance.now() - t < 300; ); }))
    },
    steps = (all) => new Set(all.map(Number).filter((x) => x > 0.02 && x < 0.98)).size
  let page = null
  const came = await film(slow(() => row('billing-api').querySelector('button.open').click()), 1200, () => ((page ??= D()), page ? +getComputedStyle(page).opacity : 0))
  ok('a repo fades in, also on a slow computer', came[1] < 0.1 && came.at(-1) === 1, came)
  await z(600)
  const next = await film(slow(() => D().querySelectorAll('.bar input')[1].click()), 1200, () => +getComputedStyle([...D().querySelectorAll('.pane > .tab')].find((e) => !e.hidden)).opacity)
  ok('and so does History', next[1] < 0.1 && next.at(-1) === 1, next)
  const gone = await film(() => page.querySelector('.home').click(), 700, fades(page))
  ok('it fades out again', steps(gone) > 0 && !page.isConnected, gone)
}
