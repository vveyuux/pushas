$('nav .plus').closest('button').blur()
;[...$$('nav button')]
  .find((b) => /^(Add account|เพิ่ม account)$/.test((b.ariaLabel || b.innerText || b.title).trim()) || /^(Add account|เพิ่ม account)$/.test(b.textContent.trim()))
  .click()
await z(900)
const pickH = async (n) => {
    D().querySelector('.pair .choice').click()
    await z(350)
    const o = [...$$('.list[popover]:popover-open [role=option]')].find((e) => e.innerText.includes(n))
    if (!o) throw Error('no ' + n)
    o.click()
    await z(500)
  },
  u = () => D().querySelector('.user')
ok('plain hosts ask nothing more', !u())
await pickH('Launchpad')
ok('launchpad wants a name', !!u() && u().querySelector('input').required, u()?.innerText)
await pickH('Azure DevOps')
ok('azure does not', !u())
await pickH('CodeCommit')
ok(
  'codecommit shows its region to change',
  D().querySelector('.typed input').value.startsWith('git-codecommit.') && !!u() && !u().querySelector('input').required,
)
D().querySelector('.typed button').click()
await z(400)
await pickH(document.documentElement.lang === 'th' ? 'Host อื่น' : 'Other host')
type(D().querySelector('.typed input'), 'ssh://forgejo@git.acme.example:2222/ann/shop.git')
await z(400)
ok('reads the user from a link', u().querySelector('input').value === 'forgejo')
type(D().querySelector('input.field'), 'Server')
type(D().querySelectorAll('.pair input')[0], 'Ann')
type(D().querySelectorAll('.pair input')[1], 'ann@acme.example')
fits('own server')
window.__saved = null
const inv = __TAURI_INTERNALS__.invoke
__TAURI_INTERNALS__.invoke = async (c, a, o) => {
  if (c === 'save_account') {
    __saved = a.account
    throw 'stop here'
  }
  return inv(c, a, o)
}
D().querySelector('form').requestSubmit()
await z(500)
ok('saves host, user and port', __saved?.host === 'git.acme.example' && __saved.user === 'forgejo' && __saved.port === 2222, __saved)
