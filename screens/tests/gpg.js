// The signature window with a GPG key. `sign.js` has the rest of it.
const G = __G,
  card = (i) => $$('aside article')[i],
  sw = () => D().querySelector('.toggle'),
  view = () => D().querySelector('.note .on')?.innerText ?? '',
  on = () => sw().getAttribute('aria-checked') === 'true',
  wax = () => !D().querySelector('.wax.gone') && !D().querySelector('.print.raw'),
  box = () => D().getBoundingClientRect(),
  A = (await __TAURI_INTERNALS__.invoke('load')).accounts
const same = (n, b) => {
  const h = box().height
  ok(n + ' keeps its size', Math.abs(h - b) < 0.6, [h, b])
}
if (!$$('aside article').length || !card(0).checkVisibility()) {
  ok('no cards here', true)
  return out.join('\n')
}
if (!card(0).querySelector('.more')) {
  card(0).querySelector('.pick').click()
  await z(700)
}
;[...card(0).querySelectorAll('.more .button')].at(-2).click()
await z(600)
const h = box().height
sw().click()
await z(2000)
const kind = () => [...D().querySelectorAll('.with label')].findIndex((e) => e.classList.contains('on')),
  choose = (i) => D().querySelectorAll('.with input')[i].click(),
  last = () => F.calls.filter((c) => c[0] === 'set_sign').at(-1)[1]
let sent = F.calls.length
const before = view()
for (const back of [() => choose(0), () => D().querySelector('.note .on .main').click()]) {
  choose(1)
  await z(500)
  ok('without a GPG key it says so and stays there', kind() === 1 && on() && wax() && /GnuPG/.test(view()) && F.calls.length === sent, [kind(), view()])
  same('no GPG key', h)
  fit('no GPG key')
  back()
  await z(500)
  ok('back to SSH with all it had', kind() === 0 && on() && wax() && view() === before && F.calls.length === sent, [kind(), view()])
}
choose(1)
await z(500)
G.gpg = [
  { id: 'AB12'.repeat(10), who: ['Old Laptop <old@example.com>'] },
  { id: 'CD34'.repeat(10), who: ['Ann <ann@home.example>', `${A[0].name} <${A[0].email}>`] },
]
G.slow = 1500
G.keys = []
D().querySelectorAll('.note .on .button')[1].click()
await z(1300)
ok('asks for a passphrase when it takes long', kind() === 1 && /GnuPG/.test(view()), view())
same('waits', h)
await z(1900)
G.slow = 60
ok('takes the key with this email', on() && wax() && last().gpg === G.gpg[1].id && D().querySelector('.which').innerText.includes(A[0].email), last())
same('GPG', h)
fit('GPG')
if (A[0].host === 'github.com') {
  const b = () => D().querySelector('.keys.now .button')
  b().click()
  await z(300)
  ok('copies the public half', /PGP PUBLIC KEY/.test(F.copied) && JSON.stringify(F.calls.at(-1)).includes('settings/gpg/new'), [F.copied, F.calls.at(-1)])
  b().click()
  await z(500)
  ok('that key is not there yet', !!D().querySelector('.on .warn'), view())
  G.keys = [{ key_id: G.gpg[1].id.slice(-16) }]
  b().click()
  await z(700)
  ok('and now it is', /Verified/.test(view()), view())
}
D().querySelector('.with .trigger').click()
await z(400)
const list = D().querySelector('.with [role=listbox]').getBoundingClientRect()
ok('the list stays on the screen', list.left >= 0 && list.right <= innerWidth && list.bottom <= innerHeight, list)
D().querySelector('.with [role=option]').click()
await z(2300)
ok('warns about a key of another email', last().gpg === G.gpg[0].id && D().querySelector('.on .now.warn, .on > .warn')?.innerText.includes(A[0].email), view())
same('another email', h)
G.fail = "[sign] GnuPG didn't get the passphrase of this key, so nothing is signed. Try again."
D().querySelector('.with .trigger').click()
await z(400)
D().querySelectorAll('.with [role=option]')[1].click()
await z(2300)
ok('a key that fails leaves the one before', on() && wax() && D().querySelector('.which').innerText.includes('old@') && /GnuPG/.test(view()), [view(), D().querySelector('.which').innerText])
G.fail = ''
choose(0)
await z(2300)
ok('and back to SSH', kind() === 0 && on() && wax() && last().gpg === null && /Verified|GitHub|SSH/.test(D().innerText), last())
await close()
const r = (await __TAURI_INTERNALS__.invoke('load')).repos.find((x) => x.name === 'billing-api')
ok('the repo is signed by its account', r.signer === r.account)
