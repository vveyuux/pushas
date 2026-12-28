// The lines of .gitignore: choose with a light, or write them. Git, here the mock, says what they do.
const say = (w) => __th?.[w] ?? w,
  tools = () => [...D().querySelectorAll('.keys .trigger')].at(-1),
  li = (n) => [...D().querySelectorAll('.picks li')].find((e) => e.querySelector('strong')?.innerText === n),
  box = (n) => li(n).querySelector('input'),
  area = () => D().querySelector('.lines textarea'),
  names = () => [...D().querySelectorAll('.picks strong')].map((e) => e.innerText).join(),
  save = () => D().querySelector('footer .main')
await openRepo('billing-api')
await menu(tools(), say('What stays out of git…'))
await z(500)
ok('all it could keep out', D().querySelectorAll('.picks li').length === 5 && !D().querySelector('.picks input:checked') && area().value === '', D().innerText)
ok('nothing to save yet', save().disabled)
fit('empty')
const order = names(),
  top = area().getBoundingClientRect().top
box('build/').click()
await z(16)
ok('shows at once', box('build/').checked && area().value === '/build/\n', area().value)
await z(400)
ok('and git says so too', box('build/').checked && names() === order && Math.abs(area().getBoundingClientRect().top - top) < 0.6, [names(), order])
await press(box('notes [old].txt'))
ok('writes odd names so git reads them', area().value === '/build/\n/notes\\ \\[old].txt\n' && box('notes [old].txt').checked, area().value)
await press(box('build/'))
ok('and takes its line away', area().value === '/notes\\ \\[old].txt\n' && !box('build/').checked, area().value)
type(area(), '*.log')
await z(700)
ok('reads what you write', box('report.log').checked && !box('notes [old].txt').checked, area().value)
ok('git has one of them', !!D().querySelector('.row .toggle') && /1/.test(D().querySelector('.row strong').innerText), D().innerText)
fit('known')
await press(box('report.log'))
ok('back in although a line says no', area().value === '*.log\n!/report.log\n' && !box('report.log').checked, area().value)
await press(box('report.log'))
ok('and out again', area().value === '*.log\n' && box('report.log').checked, area().value)
type(area(), '*.log\n/report.log')
await z(700)
await press(box('report.log'), 600)
ok('its line goes, and the other one gets an answer', area().value === '*.log\n!/report.log\n' && !box('report.log').checked, area().value)
await press(D().querySelector('.row .toggle'))
W.fail = ['.gitignore was changed in the meantime. Open it again to see how it is now.']
await press(save(), 900)
ok('stays open when it goes wrong', !!area() && area().value.startsWith('*.log') && toasts().length === 1, toasts())
await clear()
await press(save(), 900)
ok(
  'saves it',
  acted().act === 'rules' && acted().text === '*.log\n!/report.log\n' && acted().seen === null && acted().out.join() === 'logs/kept.log' && !area() && toasts().length === 1,
  [acted(), toasts()],
)
await clear()
W.rules = 'dist/\n'
await menu(tools(), say('What stays out of git…'))
await z(500)
ok('opens what is there', area().value === 'dist/\n' && !D().querySelector('.usual') && save().disabled)
type(area(), '')
await z(500)
await press(D().querySelector('.usual'), 500)
ok('the usual ones', /node_modules/.test(area().value) && box('node_modules/').checked, area().value)
await close()
await menu(file('App.svelte').querySelector('.trigger') ?? tools(), say('What stays out of git…'))
await z(500)
ok('also from a file', !!area())
await close()
