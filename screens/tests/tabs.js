// The repos you have open stand side by side, and each one stays as you left it.
const tab = (n) => [...D().querySelectorAll('.strip .tab')].find((e) => e.innerText.trim() === n),
  names = () => [...D().querySelectorAll('.strip .tab')].map((e) => e.innerText.trim() + (e.classList.contains('on') ? '*' : '')).join(),
  shown = () => [...D().querySelectorAll('.page')].filter((e) => !e.hidden),
  box = () => D().getBoundingClientRect()
await openRepo('billing-api', 1)
ok('it takes the whole window', box().width === innerWidth && box().height === innerHeight, [box().width, box().height])
ok('and has a tab', names() === 'billing-api*', names())
fit('a repo')
const deck = () => shown()[0].querySelector('.deck'),
  row = (n) => shown()[0].querySelectorAll('.list .row')[n]
row(3).click()
await z(700)
const wide = innerWidth >= 760
ok('a commit shows what changed in it', deck().classList.contains('open') && deck().querySelectorAll('li').length > 0, deck().className)
if (wide) ok('with the code beside it', !!deck().querySelector('.code .line'), deck().innerText.slice(0, 80))
{
  const b = [...shown()[0].querySelectorAll('.row b.branch')].find((e) => e.querySelector('i'))
  ok('a branch says that the host is as far', !!b && b.querySelector('i svg').getAttribute('viewBox') === '0 0 24 24' && b.getBoundingClientRect().right - b.querySelector('i svg').getBoundingClientRect().right < 12 && getComputedStyle(b.querySelector('i path')).stroke === 'none' && /origin\//.test(b.title), b?.title)
}
ok('and the graph is still there', shown()[0].querySelector('.view').clientHeight > 100, shown()[0].querySelector('.view').clientHeight)
const picked = () => shown()[0].querySelector('[aria-selected=true].row')?.id
const was = picked()

// To another repo and back.
D().querySelector('.more .trigger').click()
await z(350)
const other = [...$$('[popover]:not(dialog):popover-open [role=option]')].find((e) => e.innerText.trim() === 'design-tokens')
{
  const seen = await film(() => other.click(), 900, () => [D().querySelectorAll('.strip .tab')[1]?.offsetWidth, [...D().querySelectorAll('.page')].filter((e) => !e.hidden).length, getComputedStyle(D().querySelector('.front')).opacity])
  ok('its tab grows into place', between(seen.map((x) => x[0])), seen.map((x) => x[0]))
  ok('the page before stays under it while it fades in', seen.every((x) => x[1] === 2 || x[2] > 0.99), seen.map((x) => x.slice(1)))
}
ok('another one gets a tab too', names() === 'billing-api,design-tokens*' && shown().length === 1, names())
fit('two tabs')
await press(tab('billing-api').querySelector('.name'), 700)
ok('one press and you are back', names() === 'billing-api*,design-tokens' && $$('dialog[open]').length === 1, names())
ok('where you were', picked() === was, [picked(), was])
await hold({ key: 'Tab', ctrlKey: true }, 700)
ok('Ctrl Tab goes to the next', names() === 'billing-api,design-tokens*', names())
await hold({ key: '1', metaKey: true }, 700)
ok('a number goes to that one', names() === 'billing-api*,design-tokens', names())
{
  const one = tab('billing-api'),
    seen = await film(() => one.querySelector('.shut').click(), 900, () => [one.offsetWidth, [...D().querySelectorAll('.page')].filter((e) => !e.hidden).length, getComputedStyle([...D().querySelectorAll('.page')].at(-1)).opacity])
  ok('a closed one gives its room back bit by bit', between(seen.map((x) => x[0])), seen.map((x) => x[0]))
  ok('and its page waits below the next one', seen.every((x) => x[1] === 2 || x[2] > 0.99), seen.map((x) => x.slice(1)))
}
ok('the one beside it comes to the front', names() === 'design-tokens*', names())
ok('they are kept', localStorage.getItem('tabs') === JSON.stringify(['/Users/ann/code/design-tokens']) || JSON.parse(localStorage.getItem('tabs')).length === 1, localStorage.getItem('tabs'))
await press(D().querySelector('.home'), 600)
ok('and home are all repos', !D(), $$('dialog[open]').length)

// A double click goes to a branch, in the graph and beside it.
await openRepo('billing-api', 1)
const twice = async (e) => {
  const { left: clientX, top } = e.getBoundingClientRect()
  const once = (type) => e.dispatchEvent(new MouseEvent(type, { bubbles: true, cancelable: true, clientX, clientY: top + 8 }))
  once('click')
  await z(120) // as fast as a hand, while the list still makes room for the commit
  once('click')
  once('dblclick')
  return z(900)
}
const at = [...shown()[0].querySelectorAll('.list .row')].findIndex((e) => !e.querySelector('b'))
W.refs.branches[1].id = W.refs.remotes[0].branches[1].id = '0'.repeat(40)
await twice(row(at))
{
  const all = [...$$('[popover]:not(dialog):popover-open [role=option]')],
    list = all[0]?.parentElement.getBoundingClientRect(),
    line = row(at).getBoundingClientRect()
  ok('no branch there, so it asks', acts('switch') === 0 && acts('detach') === 0 && all.length === 2 && !toasts().length, [toasts(), W.acts])
  ok('right where you pressed', !!list && Math.min(Math.abs(list.top - line.top), Math.abs(list.bottom - line.top)) < 20, [list, line])
  all[0].click()
  await z(600)
}
ok('and goes there without one', acted()?.act === 'detach', acted())
await clear()
const label = [...shown()[0].querySelectorAll('.row b.branch')].find((e) => !e.classList.contains('current')),
  commit = (await __TAURI_INTERNALS__.invoke('graph', { path: '/Users/ann/code/billing-api', skip: 0 })).find((c) => c.refs.includes('/' + label?.title.split('\n')[0]))
W.refs.branches[1] = { ...W.refs.branches[1], name: label.title.split('\n')[0], id: commit.id }
await z(2100)
await twice(label)
ok('its name in the graph', acted().act === 'switch' && acted().name === W.refs.branches[1].name, acted())
await clear()

// Commits nobody else has are left behind, and it says so after it went there.
W.left = ['1'.repeat(40), 2]
const b = D().querySelector('.bar .branch')
if (!b.disabled) await press(b, 450)
await twice(ref('fix/late-bank').querySelector('.ref'))
ok('goes there, and says what no branch has', acted().name === 'fix/late-bank' && /2 commit/.test(toasts()[0]) && !!act(), toasts())
await press(act(), 600)
ok('with a way to keep them', D().querySelectorAll('input.field').length > 0 && $$('dialog[open]').length === 2)
