// What you changed goes into an older commit, from the box or from the history.
await openRepo('billing-api')
const key = () => D().querySelector('.amend .key.into'),
  rows = () => [...pal().querySelectorAll('.way')].map((e) => [e.querySelector('.label').textContent, e.querySelector('small').textContent, !!e.querySelector('.mark svg')])
fit('box')
ok('a key beside the last commit', !!key() && !key().disabled)
const were = structuredClone([W.work.staged, W.work.changed])
await press(key(), 600)
ok('those with the same files are on top', rows().length === 6 && !!rows()[0][1] && !!rows()[1][1] && !rows()[2][1] && /wip|Fix a typo/.test(rows()[2][0]), rows())
ok('says what the host has', /GitHub/.test(rows().at(-1)[1]), rows().at(-1))
type(pal().querySelector('input'), 'round')
await z(150)
ok('finds one by name', rows().length === 1, rows())
const n = W.acts.length
document.activeElement.dispatchEvent(new KeyboardEvent('keydown', { key: 'Enter', bubbles: true, cancelable: true }))
await z(900)
ok('only what is staged goes', W.acts.length === n + 1 && acted().act === 'into' && acted().id === W.drafts[3].id && !W.work.staged.length && !pal(), acted())
ok('and can come back', toasts().length === 1 && !!act(), toasts())
await press(act(), 900)
ok('staged as before', acted().act === 'rewind' && acted().staged && W.work.staged.length === were[0].length, acted())
await clear()
W.work.staged = []
await z(1800)
await press(key(), 600)
await press(pal().querySelector('.way'), 1200)
ok('without anything staged it takes all', W.acts.at(-2).act === 'stage' && W.acts.at(-2).files.length === were[1].length && acted().act === 'into', W.acts.slice(-2))
await clear()
W.work.staged = []
W.work.changed = []
await z(1800)
ok('nothing to put anywhere', key().disabled)

// From the history.
;[W.work.staged, W.work.changed] = were
await z(1800)
await press(D().querySelectorAll('.bar input')[1], 1300)
const say = (w) => __th?.[w] ?? w
let found
for (const r of [...D().querySelectorAll('.list .row')].slice(0, 6)) {
  const q = r.getBoundingClientRect()
  r.dispatchEvent(new MouseEvent('contextmenu', { bubbles: true, cancelable: true, clientX: q.left + 60, clientY: q.top + 9 }))
  await z(400)
  found = [...$$('[popover]:not(dialog):popover-open [role=option]')].find((e) => e.innerText.trim() === say('Put what is staged in it'))
  if (found) break
  await hold({ key: 'Escape' }, 300)
}
ok('is in the menu of a commit', !!found)
await press(found, 900)
ok('and does the same', acted().act === 'into' && toasts().length === 1, acted())
await clear()
W.fail = ['[pushed] Commits that are already on the host would change (2). It is safer to make a new commit.']
;[W.work.staged, W.work.changed] = were
await z(1800)
await press(D().querySelector('.bar input'), 600)
await press(key(), 600)
await press([...pal().querySelectorAll('.way')].at(-1), 1500)
ok('asks before it changes what is on the host', F.asked.length === 1 && acted().act === 'anyway' && acted().deed.act === 'into', [F.asked, acted()])
