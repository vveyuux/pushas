const inp = () => pal().querySelector('input'),
  names = () => [...pal().querySelectorAll('.way')].map((e) => e.querySelector('.label').textContent),
  chips = () => [...D().querySelectorAll('.with button')].map((e) => e.innerText.trim()),
  ask = () => press(D().querySelector('.box .key.person'), 500),
  boxH = () => D().querySelector('.box').offsetHeight
await openRepo('billing-api')
const tall = boxH()
await ask()
ok('asks who', !!pal() && names()[0] === 'Bo Chan' && names().length === 5, names())
ok('not yourself', !names().includes('Ann Lee'), names())
fit('who')
await hold({ key: 'Enter' }, 600)
ok('is on the commit', chips().join() === 'Bo Chan' && !pal(), chips())
fit('one')
ok('the list makes room', boxH() >= tall && boxH() < tall + 60, [tall, boxH()])
await ask()
ok('the one you chose is gone from the list', names()[0] !== 'Bo Chan', names())
type(inp(), 'riv')
await z(80)
await hold({ key: 'Enter' }, 600)
ok('two', chips().length === 2, chips())
fit('two')
await ask()
type(inp(), 'Eve Stone')
await z(80)
ok('somebody else is always there', names().length === 1, names())
await hold({ key: 'Enter' }, 700)
const f = () => [...D().querySelectorAll('form input')]
ok(
  'takes the name along',
  f()[0]?.value === 'Eve Stone',
  f().map((e) => e.value),
)
type(f()[1], 'eve')
D().querySelector('form').requestSubmit()
await z(400)
ok('wants an email', !!D().querySelector('.error'), D().innerText)
type(f()[1], 'eve@acme.dev')
D().querySelector('form').requestSubmit()
await z(700)
ok('three', chips().length === 3, chips())
await press(D().querySelectorAll('.with button')[1], 500)
ok('a click takes one away', chips().length === 2, chips())
type(subj(), 'Round the total')
await z(100)
await press(go(), 900)
ok('they are in the message', acted().message === 'Round the total\n\nCo-authored-by: Bo Chan <bo@acme.dev>\nCo-authored-by: Eve Stone <eve@acme.dev>', acted())
ok('and gone after that', !chips().length && boxH() === tall, [chips(), boxH()])
W.work.last = { subject: 'Round the total', body: 'Why not\n\nCo-authored-by: Bo Chan <bo@acme.dev>', pushed: false }
await z(1900)
await press(D().querySelector('.toggle'), 500)
ok('come back when you change that commit', chips().join() === 'Bo Chan' && D().querySelector('.box textarea').value === 'Why not', [
  chips(),
  D().querySelector('.box textarea').value,
])
{
  const seen = await film(() => D().querySelector('.toggle').click(), 500, () => ((e) => [e.offsetHeight, e.offsetWidth - e.clientWidth, boxH()])(D().querySelector('.box textarea')))
  ok('they glide away', between(seen.map((x) => x[2])), seen)
  ok('and what you write in keeps its size, without a bar', seen.every(([high, bar]) => high >= seen[0][0] && bar < 4), seen)
}
ok('and go with it', !chips().length && !subj().value, chips())
W.people = []
await ask()
ok('nobody yet, but still somebody else', names().length === 1, names())
pal().dispatchEvent(new Event('cancel', { cancelable: true }))
await z(500)
await close()
await z(300)
W.template = { text: 'feat: \n\nWhy:', hint: 'Say what was wrong.\nIn one line.' }
W.work.changed = [{ path: 'a.ts', kind: 'M', from: null, repo: false }]
await openRepo('billing-api')
ok(
  'begins with the template',
  subj().value === 'feat: ' && D().querySelector('.box textarea').value === 'Why:' && /wrong/.test(D().querySelector('.box textarea').placeholder),
  subj().value,
)
ok('which is no message yet', go().disabled)
fit('template')
type(subj(), 'feat: refunds')
await z(100)
ok('now it is', !go().disabled)
await press(go(), 900)
ok('goes in', acted().message === 'feat: refunds\n\nWhy:', acted())
ok('and the next one begins the same', subj().value === 'feat: ', subj().value)
