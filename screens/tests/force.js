F.change['billing-api'] = {}
for (const r of (await __TAURI_INTERNALS__.invoke('load')).repos) if (r.name === 'billing-api') F.change[r.path] = { ...F.change[r.path], ahead: 3, behind: 2 }
W.refs.branches[0].behind = 2
await z(1500)
await openRepo('billing-api')
const n = count('push')
await press(D().querySelector('.key.push'), 900)
const danger = () => D().querySelector('.button.danger')
ok('a push that can not work shows why', count('push') === n && !!danger() && D().querySelectorAll('.row').length === 3, D()?.innerText)
ok('what is only there comes first', !D().querySelector('.row').classList.contains('again'))
ok('not before you know', danger().disabled)
fit('force')
await press(D().querySelector('.toggle'), 300)
ok('then it can', !danger().disabled)
W.fail = ['[moved] Someone pushed to github.com in the meantime, so nothing was replaced. Look again at what is there.']
await press(danger(), 900)
ok('someone was faster', !!D().querySelector('.bad[role=alert]') && danger().disabled && count('forced') === 2, D().innerText)
fit('moved')
await press(D().querySelector('.toggle'), 300)
await press(danger(), 900)
ok('replaces what it showed', last('replace')?.there === W.forced.there && toasts().length === 1 && !danger(), last('replace'))
await press(act(), 900)
ok('and takes it back', last('replace').back === W.forced.there && last('replace').there === W.work.head, last('replace'))
await clear()
W.forced.leaving = W.forced.leaving.slice(1)
W.forced.main = false
await press(D().querySelector('.key.push'), 900)
ok('no switch when nothing is lost', !D().querySelector('.toggle') && !danger().disabled, D().innerText)
await press([...D().querySelectorAll('footer .button')][1], 900)
ok('or pulls', count('pull') === 1 && !danger())
await clear()
W.fail = ['[pushed] Commits that are already on the host would change (2). It is safer to merge.']
F.say = false
await menu(ref('feature/refunds').querySelector('.trigger'), 2)
await z(300)
ok('says what is on the host and asks right away', /\(2\).*force push/s.test(F.asked.at(-1)) && !toasts().length && acted().act === 'rebase', [F.asked.at(-1), toasts()])
F.say = true
W.fail = ['[pushed] Commits that are already on the host would change (2). It is safer to merge.']
await menu(ref('feature/refunds').querySelector('.trigger'), 2)
await z(700)
ok('does it when you say so', acted().act === 'anyway' && acted().deed.act === 'rebase', acted())
await clear()
