// A merge asks how: ahead, with a commit, or all of it as one. A hook that says no can be left out once.
await openRepo('billing-api')
const side = async () => {
    const b = D().querySelector('.bar .branch')
    if (!b.disabled) await press(b, 450)
    await menu(ref('feature/refunds').querySelector('.trigger'), 1)
    await z(500)
  },
  way = (i) => D().querySelectorAll('.ways input')[i],
  dots = () => [...D().querySelectorAll('.map i')].filter((e) => e.classList.contains('on')).length,
  ok2 = () => D().querySelector('footer .main')
await side()
ok('asks how, and only ahead is chosen', D().querySelectorAll('.ways input').length === 3 && way(0).checked && dots() === 5, [D().innerText, dots()])
ok('asked what comes', last('coming').name === 'refs/heads/feature/refunds')
fit('merge')
const spots = () => [...D().querySelectorAll('.map i')].map((e) => e.style.left + e.style.top).join()
const was = spots()
way(1).click()
await z(400)
ok('a commit that brings them together', dots() === 6 && spots() === was, dots())
way(2).click()
await z(500)
ok('one commit, and the branch stays behind', dots() === 3 && D().querySelectorAll('.map i.ring').length === 3 && spots() === was, dots())
fit('squash')
const [one, all] = [D().querySelector('input.field'), D().querySelector('textarea')]
ok('the message is there already', one.value === 'Refunds' && all.value === '- Test refunds\n- Refund an order in parts\n- Show refunds on the invoice', [one.value, all.value])
type(one, ' ')
await z(60)
ok('not without a message', ok2().disabled)
type(one, 'Refund orders')
await z(60)
W.clashes = true
const were = structuredClone([W.work.staged, W.work.changed])
await press(ok2(), 1000)
ok(
  'squashes, and says who wrote it too',
  acted().how === 'squash' && acted().message === 'Refund orders\n\n- Test refunds\n- Refund an order in parts\n- Show refunds on the invoice\n\nCo-authored-by: Bo Chan <bo@acme.dev>',
  acted(),
)
const box = () => D().querySelector('.changes .doing')
ok('a clash waits in the changes', /squash/i.test(box()?.innerText) && /feature\/refunds/.test(box()?.innerText), D().innerText.slice(0, 300))
W.work.clash = []
W.work.halfway = null
;[W.work.staged, W.work.changed] = were
W.clashes = false
await z(1800)
await clear()
await side()
ok('remembers how, for this repo', way(2).checked)
way(0).click()
await z(100)
await press(ok2(), 900)
ok('only ahead', acted().how === 'plain' && acted().message === '' && toasts().length === 1 && !!act(), acted())
await clear()
W.coming = { ...W.coming, own: 2, always: true, count: 1, commits: [{ ...W.coming.commits[1] }] }
localStorage.removeItem('joins')
await side()
ok('with commits on both sides there are two ways', D().querySelectorAll('.ways input').length === 2 && way(0).checked && dots() === 5, dots())
way(1).click()
await z(400)
ok('one commit keeps what it said', D().querySelector('input.field').value === 'Refund an order in parts' && D().querySelector('textarea').value === 'The bank wants one call for each part.')
fit('squash of one')
await esc()

// A hook that says no.
await press(D().querySelector('.bar input'), 500)
type(subj(), 'Count every item')
await z(100)
W.fail = ['[check] A check of this repo stopped the commit:\n2 problems in total.ts']
await press(go(), 800)
ok('says what the hook said', toasts().length === 1 && /2 problems/.test(toasts()[0]) && subj().value === 'Count every item', toasts())
const n = W.acts.length
await press(act(), 1000)
ok('and commits without it', W.acts.length === n + 1 && acted().act === 'unchecked' && acted().deed.message === 'Count every item', acted())
ok('then the box is empty again', subj().value === '' && !W.work.staged.length, subj().value)
await clear()
type(subj(), 'And now')
await z(100)
await press(go(), 900)
ok('the next one is checked again', acted().act === 'commit', acted())
