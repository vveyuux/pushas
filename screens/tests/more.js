const set = async (n) => {
    const b = $('nav .trigger[aria-label="' + (document.documentElement.lang === 'th' ? 'ตั้งค่า' : 'Settings') + '"]')
    await menu(b, n)
    await z(250)
  },
  esc = async () => {
    D().dispatchEvent(new Event('cancel', { cancelable: true }))
    await z(450)
  },
  main = () => D().querySelector('footer .main')
// This window never has the real focus, so the ring itself can't be seen here.
ok('no rings until a key is pressed', 'mouse' in document.documentElement.dataset)
await cmdk({ key: '/' })
ok('the keys by key', !!D() && D().querySelectorAll('kbd').length > 25, D()?.innerText.slice(0, 60))
fit('keys')
{
  const g = D().querySelector('.scroll'),
    b = g.getBoundingClientRect()
  ok(
    'there is room to read them',
    b.height > Math.min(400, innerHeight - 240) &&
      g.scrollWidth <= g.clientWidth + 1 &&
      [...D().querySelectorAll('section')].every((e) => e.getBoundingClientRect().right <= b.right),
    [b.height, g.scrollWidth, g.clientWidth],
  )
}
const kbd = (k) => [...D().querySelectorAll('kbd')].filter((e) => e.textContent === k)
window.dispatchEvent(new KeyboardEvent('keydown', { key: 'ArrowDown' }))
await z(60)
ok('those you press go down', kbd('↓').length > 3 && kbd('↓').every((e) => e.classList.contains('down')) && !kbd('↑')[0].classList.contains('down'))
window.dispatchEvent(new KeyboardEvent('keyup', { key: 'ArrowDown' }))
await z(60)
ok('and up again', !D().querySelector('.down'))
await cmdk({ key: '/' })
ok('the same key closes it', !D())
F.fail.push = ["git failed: fatal: '/Users/ann/code/search-worker' broke for Ann Lee at git@github.com:acme/search-worker.git"]
row('search-worker').querySelector('.next .key').click()
await z(700)
ok('an error nobody knows can be reported', !!act(), toasts())
await press(act(), 600)
const al = () => D().querySelector('#along').value
ok('shows what goes along', /PushAs \d/.test(al()) && /macOS/.test(al()) && /git failed/.test(al()), al())
ok('without what is yours', !/ann|acme|search/i.test(al()), al())
fit('report')
type(D().querySelector('textarea.field'), 'I pressed Push & it broke')
await z(50)
await press(main(), 600)
const u = JSON.stringify(F.calls.filter((c) => /open/.test(c[0])).at(-1))
ok('opens the page with all of it', /issues\/new\?title=I%20pressed%20Push%20%26/.test(u) && /macOS/.test(u) && !D(), u)
await clear()
await set(T0.shim)
ok('the command is off', D().querySelector('.toggle').getAttribute('aria-checked') === 'false' && !D().querySelector('.toggle').disabled)
W.line = 'export PATH="/Users/ann/.local/bin:$PATH"'
await press(D().querySelector('.toggle'), 700)
ok(
  'goes on, and says what else to do',
  D().querySelector('.toggle').getAttribute('aria-checked') === 'true' && /local/.test(D().querySelector('.line').innerText),
  D().innerText,
)
fit('shim')
await press(D().querySelector('.line'))
ok('copies it', /export PATH/.test(F.copied))
W.fail = ["There's another /Users/ann/.local/bin/pushas already, and that one stays."]
await press(D().querySelector('.toggle'), 700)
ok('stays as it was when that fails', D().querySelector('.toggle').getAttribute('aria-checked') === 'true' && !!D().querySelector('.error'), D().innerText)
await press(D().querySelector('.toggle'), 700)
ok('and goes off', D().querySelector('.toggle').getAttribute('aria-checked') === 'false' && !D().querySelector('.line'))
await press(main(), 500)
await set(T0.move)
fit('move')
W.saveas = null
await press(D().querySelectorAll('.ways button')[0], 300)
ok('no file, nothing saved', !count('save_accounts') && !!D())
W.saveas = '/Users/ann/Desktop/pushas-accounts.json'
await press(D().querySelectorAll('.ways button')[0], 700)
ok('saves them', last('save_accounts')?.to === W.saveas && !D() && toasts().length === 1, toasts())
await clear()
await set(T0.move)
W.pick = '/tmp/x.json'
W.fail = ['This file has no accounts of PushAs in it.']
await press(D().querySelectorAll('.ways button')[1], 400)
ok('another file is told', !!D().querySelector('.error') && !!D().querySelector('.ways'))
await press(D().querySelectorAll('.ways button')[1], 600)
const li = () => [...D().querySelectorAll('li button')]
ok('shows what is in it', li().length === 3 && li()[2].disabled && li()[0].getAttribute('aria-checked') === 'true', D().innerText)
fit('offers')
await press(li()[0])
ok('one less', li()[0].getAttribute('aria-checked') === 'false' && !main().disabled, main().innerText)
await press(li()[1])
ok('nothing left to do', main().disabled)
await press(li()[0])
await press(main(), 900)
ok('takes in what you chose', JSON.stringify(last('take_accounts').chosen) === '[0]' && !D() && toasts().length === 1, [last('take_accounts'), toasts()])
await clear()
W.visit = C + 'checkout-web/src/deep'
F.emit('visit')
await z(900)
ok('a folder from the terminal opens its repo', D()?.querySelector('h2').innerText === 'checkout-web', D()?.innerText.slice(0, 40))
W.visit = C + 'billing-api'
F.emit('visit')
await z(900)
ok('and another one after that', D()?.querySelector('h2').innerText === 'billing-api')
