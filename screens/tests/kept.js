// What you wrote or chose stays, whatever you look at meanwhile, and goes nowhere you didn't mean.
const tabs = (i) => press(D().querySelectorAll('.bar input')[i], 600),
  toggle = () => D().querySelector('.toggle'),
  on = () => toggle().getAttribute('aria-checked') === 'true',
  saved = () => JSON.parse(localStorage.getItem('drafts'))[C + 'billing-api']
await openRepo('billing-api')
const head = W.work.head

// The words of the last commit are only for that one.
await press(toggle())
ok('changes the last commit', on() && subj().value === 'Add invoice export', subj().value)
W.work.head = 'e'.repeat(40)
W.work.last = { subject: 'From a terminal', body: '', pushed: false }
await z(1900)
ok('another one came, so its words are gone', !on() && subj().value === '', [on(), subj().value])
await press(toggle())
type(subj(), 'My own words')
await z(100)
W.work.head = head
W.work.last = { subject: 'Add invoice export', body: '', pushed: false }
await z(1900)
ok('yours stay, for a commit of its own', !on() && subj().value === 'My own words', [on(), subj().value])
ok('also when the app closes', saved()?.subject === 'My own words' && !saved().was, saved())

// While git is at it nobody types into nothing, and what goes the second time is what is there by then.
W.fail = ['[check] A check of this repo stopped the commit:\n3 lint errors']
go().click()
await z(30)
ok('the words wait', subj().readOnly)
await z(900)
ok('and are free again', !subj().readOnly && !!act())
type(subj(), 'Better words')
await z(100)
await press(act(), 900)
ok('commits what it says now', acted().act === 'unchecked' && acted().deed.message === 'Better words', acted())
ok('then nothing is left of it', !subj().value && !saved(), saved())

// The cards.
await clear()
await tabs(1)
W.drafts[0].pushed = false
await press(by(T0.tidy), 700)
const cards = () => [...D().querySelectorAll('.tidy .card')],
  key = (i, k) => cards()[i].querySelector('.keys .' + k)
await press(key(0, 'join'), 450)
ok('two in one', cards().length === 5)
await tabs(0)
await tabs(1)
await press(by(T0.tidy), 700)
ok('the cards are as you left them after another tab', cards().length === 5, cards().length)
while (D()) await esc()
await openRepo('billing-api')
await tabs(1)
await press(by(T0.tidy), 700)
ok('and after the window was closed', cards().length === 5, cards().length)
W.drafts = [{ ...W.drafts[0], id: 'f'.repeat(40), subject: 'New on top' }, ...W.drafts]
W.work.head = 'f'.repeat(40)
await z(2000)
ok('a new commit comes on top', cards().length === 6 && /New on top/.test(cards()[0].innerText), cards().map((c) => c.innerText))
W.drafts = W.drafts.slice(2)
W.work.head = W.drafts[0].id
await z(2000)
ok('and it says so when they begin again', cards().length === 5 && toasts().length === 1, [cards().length, toasts()])
await clear()
await press(key(0, 'join'), 450)
// What you press in a message waits for what still runs.
W.slowwork = 700
D().querySelector('.tidy footer .main').click()
for (let i = 0; i < 60 && !act(); i++) await z(16)
act().click()
await z(2600)
W.slowwork = 8
ok('taken back at once, it still comes back', acts('rewrite') === 1 && acts('rewind') === 1, W.acts.slice(-3))
await clear()

// Commit and push while it asks the host.
await tabs(0)
W.work.staged = [{ path: 'a.ts', kind: 'M', from: null, repo: false }]
await z(1800)
type(subj(), 'Add a')
await z(100)
F.net = 1200
by(T0.fetch).click()
await z(60)
await press(by(T0.commitpush), 700)
ok('the push waits', acted().act === 'commit' && !count('push'), F.calls.map((c) => c[0]))
await z(2600)
ok('and goes after it', count('push') === 1, F.calls.map((c) => c[0]))
await clear()

// A branch that follows one with another name.
F.net = 100
F.fail.push = ['[aim] feature follows ann/fix, which has another name. Push to that one, or make feature on github.com?']
await press(by(T0.push), 700)
{
  const ways = [...D().querySelector('.toast .text').querySelectorAll('.button')]
  ok('two ways to go', ways.length === 2 && /ann\/fix/.test(ways[0].innerText) && /feature/.test(ways[1].innerText), ways.map((w) => w.innerText))
  await press(ways[0], 700)
  ok('goes where you said', last('push').to === 'ann/fix', last('push'))
}
await clear()

// Every file that clashes keeps what you chose in it.
W.work.staged = W.work.changed = []
W.work.clash = ['src/bank/pay.ts', 'README.md'].map((path) => ({ path, kind: 'UU', from: null, repo: false }))
W.work.halfway = { what: 'merge', ours: 'main', theirs: 'feature/refunds', at: 0, of: 0, abort: true }
await z(1900)
const ways = (i) => D().querySelectorAll('.clash .glass section')[i].querySelectorAll('.ways .button'),
  look = async (name) => {
    await shut()
    await press(file(name), 500)
  }
await look('pay.ts')
await press(ways(0)[4], 400)
type(D().querySelector('.clash textarea'), 'mine')
await z(100)
await look('README')
await look('pay.ts')
ok('what you wrote in one is still there', D().querySelector('.clash textarea')?.value === 'mine', D().querySelector('.clash').innerText)
W.clash = { ...W.clash, seen: 'c', parts: [...W.clash.parts.slice(0, -1), { same: 'and more\n}\n' }] }
await z(1900)
ok('also after something else in the file changed', D().querySelector('.clash textarea')?.value === 'mine')
F.say = false
const asks = F.asked.length
await press(D().querySelector('.clash footer .button'), 500)
ok('one side for all of it asks first', F.asked.length === asks + 1 && !acts('take'), F.asked)
F.say = true
await press(D().querySelector('.clash footer .button'), 700)
ok('and then takes it', acted().act === 'take' && acted().side === 'ours', acted())
