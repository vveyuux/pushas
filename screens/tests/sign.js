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
const pick = async (i) => {
  if (!card(i).querySelector('.more')) {
    card(i).querySelector('.pick').click()
    await z(700)
  }
}
const sealed = (i) => getComputedStyle(card(i).querySelector('.seal')).opacity === '1'
if (!$$('aside article').length || !card(0).checkVisibility()) {
  ok('no cards here', true)
} else {
  await pick(0)
  ok('no wax yet', !sealed(0))
  const btn = [...card(0).querySelectorAll('.more .button')].at(-2)
  ok('a button for it', /Signature|ลายเซ็น/.test(btn.innerText), btn.innerText)
  btn.click()
  await z(600)
  ok('opens off', !on() && !wax(), D().innerText)
  fit('sign')
  const kids = () =>
    JSON.stringify(
      [...D().children]
        .map((e) => [e.tagName, e.offsetHeight])
        .concat([...D().querySelectorAll('.note > div,.note p,.keys')].map((e) => [e.className.replace(/svelte-\w+/g, ''), e.offsetHeight])),
    )
  const h = box().height,
    k0 = kids()
  const off = view()
  sw().click()
  await z(40)
  ok('goes on at once', on())
  await z(2000)
  ok('stamped', on() && wax() && G.on[A[0].id] === true)
  same('on', h)
  ok('another text', view() !== off && view().length > 20, view())
  fit('sign on')
  if (A[0].host === 'github.com') {
    const b = () => [...D().querySelectorAll('.keys.now .button')]
    ok('asks for the key', b().length === 2, view())
    ok('asks nobody by itself', G.asked === 0)
    b()[0].click()
    await z(300)
    ok('copies and opens', F.copied === A[0].public_key && F.calls.some((c) => /open/.test(c[0]) && JSON.stringify(c[1]).includes('settings/ssh/new')), [
      F.copied,
      F.calls.slice(-2),
    ])
    same('copied', h)
    if (box().height !== h) out.push(k0, kids())
    b()[0].click()
    await z(500)
    ok('not there yet', !!D().querySelector('.on .warn') && G.asked === 2, view())
    same('missing', h)
    G.pushes = [{ key: A[0].public_key.split(' ').slice(0, 2).join(' ') }]
    b()[0].click()
    await z(700)
    ok('there, but only for pushing', /Authentication Key/.test(view().split('\n').join(' ')) && D().querySelector('.on .now.warn').innerText.includes('Authentication'), view())
    same('only for pushing', h)
    fit('only for pushing')
    fit('missing')
    G.down = true
    b()[0].click()
    await z(500)
    ok('no network', !!D().querySelector('.on .warn') && /GitHub/.test(view()), view())
    G.down = false
    G.keys = [{ key: A[0].public_key.split(' ').slice(0, 2).join(' ') }]
    b()[0].click()
    await z(700)
    ok('done', !D().querySelector('.keys.now')?.checkVisibility({ visibilityProperty: true, opacityProperty: true }) && /Verified/.test(view()), view())
    same('known', h)
  }
  sw().click()
  await z(700)
  ok('off again', !on() && !wax() && G.on[A[0].id] === false && view() === off, view())
  same('off', h)
  for (let i = 0; i < 7; i++) {
    sw().click()
    await z(70)
  }
  await z(2300)
  ok('many presses end where the last one was', on() && wax() && G.on[A[0].id] === true && !D().querySelector('.tilted'), [on(), wax(), G.on])
  sw().click()
  await z(600)
  G.fail = "[locked] This key has a passphrase, so git can't sign with it by itself. Add it to ssh-agent, or choose another key for this account."
  sw().click()
  await z(2200)
  ok('a key that can not sign', !on() && !wax() && /passphrase/.test(view()) && !/\[/.test(view()), view())
  same('failed', h)
  fit('failed')
  G.fail = ''
  D().querySelector('.note .on .button').click()
  await z(400)
  ok('and that message goes away', !on() && view() === off, view())
  sw().click()
  await z(2000)
  ok('and works after that', on() && wax())
  await close()
  ok('the card has its wax', sealed(0) && !sealed(1))
  card(0).querySelector('.seal').click()
  await z(500)
  ok('the wax opens it too', !!D()?.querySelector('.toggle'))
  await close()
}
G.on[A[0].id] = true
await z(1500)
await openRepo('billing-api')
const own = () => D().querySelector('.box .who > i'),
  r = (await __TAURI_INTERNALS__.invoke('load')).repos.find((x) => x.name === 'billing-api')
ok('the commit has wax when its account signs', own().classList.contains('on') === !!r.signer, [own().className, r.signer])
G.on[r.account] = true
await close()

const other = A.find((a) => a.id !== r.account)
const small = innerHeight < 500
const states = small
  ? []
  : [
      () => null,
      () => ({ state: 'good', account: r.account }),
      () => ({ state: 'good', account: other.id }),
      () => ({ state: 'good', account: null }),
      () => ({ state: 'bad', account: null }),
      () => ({ state: 'unknown', account: null }),
    ]
G.late = 450
await openRepo('billing-api')
D().querySelectorAll('.bar input')[1].click()
await z(1300)
const foot = () => D().querySelector('.history footer'),
  texts = new Set()
let tall
for (const [i, s] of states.entries()) {
  G.by = s
  D().querySelectorAll('.list .row')[i + 1].click()
  await z(300)
  const at = () => foot().querySelector('.chosen strong').getBoundingClientRect().top,
    early = at()
  ok('waits', !foot().querySelector('.by'))
  await z(550)
  const late = at()
  ok('state ' + i + ' does not jump', Math.abs(early - late) < 0.6, [early, late])
  const line = foot().querySelector('.about').children[1].innerText.trim()
  texts.add(line)
  ok('state ' + i + ' ' + line, line.length > 3 && !!foot().querySelector('.wax') === i > 0)
  tall ??= foot().offsetHeight
  ok('as tall', Math.abs(foot().offsetHeight - tall) < 1 || innerWidth < 700, [foot().offsetHeight, tall])
}
ok('six texts', small || texts.size >= 5, [...texts])
fit('history')
await close()
G.on = {}
G.foreign = [r.account, other.id]
document.dispatchEvent(new Event('visibilitychange'))
window.dispatchEvent(new Event('focus'))
await z(2500)
const line = () => [...row('billing-api').querySelectorAll('.problem')].find((e) => /signs|เซ็น/.test(e.textContent))
ok(
  'a repo signed with another key says so',
  !!line() && line().textContent.includes(other.label),
  line()?.innerText ?? [row('billing-api').innerText, innerWidth, G.foreign, r.account, !!document.querySelector('dialog[open]')],
)
line()?.querySelector('.more').click()
await z(600)
ok('and leads to the signature', D()?.querySelector('.note .on .warn')?.innerText.includes(other.label), D()?.innerText)
sw().click()
await z(2400)
ok('which solves it', !line())
await close()
