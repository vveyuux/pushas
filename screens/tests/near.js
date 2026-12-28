// What needs an answer comes up beside what you pressed, and stays out of the way after that.
const near = () => D()?.querySelector('.toasts .here'),
  corner = () => [...(D()?.querySelectorAll('.toasts > div:not(.here) .toast') ?? [])],
  down = (e) => {
    const { left, top, width, height } = e.getBoundingClientRect(),
      [clientX, clientY] = [left + Math.min(width / 2, 60), top + height / 2]
    e.dispatchEvent(new PointerEvent('pointerdown', { bubbles: true, clientX, clientY }))
    return [clientX, clientY]
  },
  far = ([x, y], box) => Math.max(box.left - x, x - box.right, 0) + Math.max(box.top - y, y - box.bottom, 0)
await openRepo('billing-api')
const b = D().querySelector('.bar .branch')
const fail = async () => {
  if (!b.disabled && !D().querySelector('.room.aside')) await press(b, 450)
  W.fail = ['[dirty] a.ts would be overwritten.']
  const it = ref('feature/refunds').querySelector('.ref'),
    at = down(it)
  it.dispatchEvent(new MouseEvent('dblclick', { bubbles: true }))
  await z(700)
  return at
}
let at = await fail()
{
  const box = near()?.getBoundingClientRect()
  ok('the way on is where you pressed', !!box && far(at, box) < 30, [at, box])
  ok('but not under the mouse', !!box && (at[1] < box.top || at[1] > box.bottom), [at, box])
  ok('all of it is there', !!box && box.left >= 0 && box.right <= innerWidth && box.top >= 0 && box.bottom <= innerHeight, box)
  ok('with its button', !!near()?.querySelector('.text .button'))
}
down(near().querySelector('.toast'))
await z(300)
ok('pressing on it keeps it', !!near())
down(D().querySelector('.bar'))
await z(400)
ok('something else brings a warning to the corner', !near() && corner().length === 1, toasts())
await clear()
await fail()
document.activeElement.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true, cancelable: true }))
await z(400)
ok('Escape is for that, not for the window', !near() && !!D()?.querySelector('.strip'))
await clear()
at = await fail()
const seen = await film(() => near().querySelector('.text .button').click(), 500, () => near()?.querySelector('.toast') && getComputedStyle(near().querySelector('.toast')).opacity)
ok('its button does it, and it fades away', acts('stash') === 1 && seen.some((x) => x > 0 && x < 1), [W.acts, [...new Set(seen)]])
await clear()

// Nothing to choose from: it says so there, and goes with the next press.
W.none = true
if (!b.disabled && !D().querySelector('.room.aside')) await press(b, 450)
{
  const key = D().querySelector('.refs .key.sweep')
  at = down(key)
  await press(key, 500)
  ok('an answer without a way on is there too', !!near()?.querySelector('.ask') && far(at, near().getBoundingClientRect()) < 40, [toasts(), at])
  down(D().querySelector('.bar'))
  await z(400)
  ok('and just goes', !near() && !toasts().length, toasts())
}
