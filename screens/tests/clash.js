await openRepo('billing-api')
W.clashes = true
W.work.staged = []
W.work.changed = []
await menu(ref('feature/refunds').querySelector('.trigger'), 1)
await z(300)
await press($$('dialog[open]').at(-1).querySelector('.main'), 900)
ok('says it clashes', toasts().length === 1 && D().querySelectorAll('.file').length === 2, [toasts(), lab()])
await clear()
fit('a clash')
const c = () => D().querySelector('.clash .glass'),
  mainB = () => D().querySelector('.clash footer .main'),
  cont = () => D().querySelector('.box .main')
ok('can not go on yet', cont().disabled && mainB().disabled)
await press(file('pay.ts'))
const w = (i) => c().querySelectorAll('section')[i].querySelectorAll('.ways .button')
await press(w(0)[4], 400)
ok(
  'writes it yourself',
  document.activeElement === c().querySelector('textarea') && c().querySelector('textarea').value.split('\n').length === 3,
  c().querySelector('textarea')?.value,
)
type(c().querySelector('textarea'), 'const timeout = 5_000')
await press(w(1)[2])
await press(mainB(), 700)
ok('and sends it', acted().picks[0] === '=const timeout = 5_000' && acted().picks[1] === 'both', acted())
W.work.clash = [{ path: 'src/bank/pay.ts', kind: 'UU', from: null, repo: false }, ...W.work.clash]
W.work.staged = []
W.clash.seen = 'b'
await z(1900)
W.clash.seen = 'a'
await z(1900)
await clear()
await press(file('pay.ts'))
ok('two places', c().querySelectorAll('section').length === 2)
await press(w(0)[0])
await press(w(1)[2])
await z(1700)
ok('what you choose stays chosen', w(0)[0].getAttribute('aria-pressed') === 'true' && !mainB().disabled, mainB().innerText)
await press(mainB(), 700)
ok('settles it', acted().act === 'settle' && acted().picks.join() === 'ours,both' && acted().seen === 'a', acted())
ok('one left', D().querySelectorAll('.head.clash + .file,.file').length >= 1 && /README/.test(lab()[0]), lab())
await press(file('README'))
await press(D().querySelectorAll('.clash footer .button')[1], 700)
ok('takes a whole side', acted().act === 'take' && acted().side === 'theirs', acted())
ok('now it can go on', !cont().disabled, D().querySelector('.box').innerText)
await clear()
await press(cont(), 700)
ok('goes on', acted().act === 'continue' && !!subj(), acted())
await clear()
W.work.halfway = { what: 'rebase', ours: 'main', theirs: 'feature/refunds', at: 2, of: 5, abort: true }
await z(2000)
ok('says how far a rebase is', /2/.test(D().querySelector('.doing span')?.innerText) && /5/.test(D().querySelector('.doing span').innerText))
fit('rebase')
F.say = false
await press(D().querySelector('.box .button'))
ok('asks before it aborts', !acts('abort') && F.asked.length > 0)
F.say = true
await press(D().querySelector('.box .button'), 700)
ok('aborts', acts('abort') === 1 && !!subj(), acted())
