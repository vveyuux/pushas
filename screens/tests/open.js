// All of a row opens its repo, where there is something to do. Its buttons still do what they did.
const name = 'billing-api',
  view = () => D()?.querySelectorAll('.bar input')[0].checked,
  spots = () => ['.letter', '.remote', '.last'].map((s) => row(name).querySelector(s)).filter((e) => e?.offsetParent),
  right = async (e) => {
    const { left, top } = e.getBoundingClientRect()
    e.dispatchEvent(new MouseEvent('contextmenu', { bubbles: true, cancelable: true, button: 2, clientX: left + 4, clientY: top + 4 }))
    await z(400)
  },
  options = () => [...$$('[popover]:not(dialog):popover-open [role=option]')]
for (const spot of [row(name), ...spots()]) {
  await press(spot, 900)
  ok('opens from ' + (spot.className || 'the name'), !!D() && view(), D()?.className)
  await press(D().querySelector('.home'), 600)
}
ok('a hand over all of it', getComputedStyle(row(name)).cursor === 'pointer')

row(name).querySelector('.tag .trigger').click()
await z(350)
ok('the account is still its own button', options().length > 1 && !D(), options().length)
options()[0].parentElement.dispatchEvent(new MouseEvent('click', { bubbles: true }))
await z(300)
ok('and so is its list', !D())
$('body').dispatchEvent(new PointerEvent('pointerdown', { bubbles: true }))
await z(300)

// The menu, where the mouse is.
await right(row(name).querySelector('strong'))
{
  const box = options()[0]?.parentElement.getBoundingClientRect(),
    at = row(name).querySelector('strong').getBoundingClientRect()
  ok('a right click has six ways', options().length === 6, options().map((e) => e.innerText))
  ok('beside the mouse', !!box && (Math.abs(box.left - at.left - 4) < 3 || box.right > innerWidth - 12) && (Math.abs(box.top - at.top - 6) < 3 || Math.abs(box.bottom - at.top - 2) < 3), [box, at])
  ok('its row stays up', getComputedStyle(row(name)).boxShadow !== getComputedStyle(row('search-worker')).boxShadow || $('.as-cards'))
}
options()[1].click()
await z(900)
ok('to the history', !!D() && !view())
await press(D().querySelector('.home'), 600)
for (const [i, call] of [[3, 'edit'], [4, 'terminal']]) {
  await right(row(name))
  options()[i].click()
  await z(400)
  ok('it does ' + call, count(call) === 1 && !D(), F.calls.map((c) => c[0]))
}
await right(row('design-tokens'))
options()[0].click()
await z(900)
ok('the menu is of the row it was on', names() === 'design-tokens' && view(), names())
await press(D().querySelector('.home'), 600)
W.several = true
await right(row(name))
options()[3].click()
await z(700)
ok('asks for an editor first', !!D() && count('edit') === 2, D()?.innerText)
await close()

// Nothing changed: then it is the history, and the view doesn't move on the way.
W.work.staged = []
W.work.changed = []
{
  const seen = await film(() => row(name).click(), 900, () => {
    const front = D()?.querySelector('.front')
    return front && getComputedStyle(front).opacity > 0 ? String(view()) : undefined
  })
  ok('nothing changed, so the history', !!D() && !view() && !!D().querySelector('.list .row'))
  ok('and it shows no other one before that', steps(seen) === 1, [...new Set(seen)])
}
await press(D().querySelector('.home'), 600)
function names() {
  return [...(D()?.querySelectorAll('.strip .tab.on') ?? [])].map((e) => e.innerText.trim()).join()
}

// The tab in front and its page are one piece: nothing of the page lies over the end of the tab.
await openRepo(name)
{
  const tab = D().querySelector('.tab.on'),
    { left, width, bottom } = tab.getBoundingClientRect(),
    top = D().querySelector('.page.front').getBoundingClientRect().top
  ok('the tab goes over the edge of its page', bottom > top && !!document.elementFromPoint(left + width / 2, top + 0.5)?.closest('.strip'), [bottom, top, document.elementFromPoint(left + width / 2, top + 0.5)?.className])
}
