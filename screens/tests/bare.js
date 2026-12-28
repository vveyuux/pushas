await openRepo('billing-api')
const glass = () => D().querySelector('.diff .glass').getBoundingClientRect(),
  left = () => D().querySelector('.changes .list').getBoundingClientRect()
if (!D().querySelector('.narrow')) {
  ok('under the name of the file', glass().top - left().top > 40, [glass().top, left().top])
  const low = glass().bottom
  W.work.changed = []
  W.work.staged = []
  await z(2600)
  ok('without a file it goes up to the list', Math.abs(glass().top - left().top) <= 1 && glass().bottom === low, [glass().top, left().top, low, glass().bottom])
  W.work.changed = [{ path: 'a.ts', kind: 'M', from: null, repo: false }]
  await z(2600)
  ok('and makes room again', glass().top - left().top > 40 && /a\.ts/.test(D().querySelector('.diff .name').innerText))
}
D().querySelectorAll('.bar input')[1].click()
await z(1300)
const field = D().querySelector('.find input')
for (const words of ['', 'a']) {
  type(field, words)
  await z(700)
  ok(
    'dots along the bar ' + words,
    /radial/.test(getComputedStyle(D().querySelector('.history .list'), '::-webkit-scrollbar-track').backgroundImage),
    getComputedStyle(D().querySelector('.history .list'), '::-webkit-scrollbar-track').backgroundImage,
  )
}
