// A message comes and goes smoothly, and the next one takes its place on the same plate.
const box = (e) => e?.getBoundingClientRect(),
  corner = () => $$('body > * .toasts:not([popover]) > div:not(.here) .toast, .toasts:not([popover]) > div:not(.here) .toast').filter((e, i, all) => all.indexOf(e) === i),
  look = () =>
    corner().map((e) => {
      const plate = box(e.querySelector('.plate'))
      return { e, kind: e.className, solid: +getComputedStyle(e).opacity, left: plate.left, top: plate.top, right: plate.right, bottom: plate.bottom, words: +getComputedStyle(e.querySelector('.text:not(.gone)')).opacity }
    }),
  far = (seen, side) => Math.max(...seen.slice(1).map((all, i) => (all[0] && seen[i][0] ? Math.abs(all[0][side] - seen[i][0][side]) : 0))),
  still = (seen) => seen.every((all) => all.length === 1 && all[0].solid === 1 && Math.abs(all[0].right - seen[0][0].right) < 1 && Math.abs(all[0].bottom - seen[0][0].bottom) < 1)
__rules.version = '9.9.9'
await __menu('changes')
await z(900)
await press([...D().querySelectorAll('.button')].find((b) => /Check|เช็ค/.test(b.innerText)), 1500)
await esc()
await z(900)
ok('there is an update', corner().length === 1 && corner()[0].matches('.update'), corner().map((e) => e.className))
fitted('it')
function fitted(n) {
  const r = box(corner()[0])
  ok(n + ' fits', r.left >= 0 && r.right <= innerWidth && corner()[0].scrollWidth <= corner()[0].clientWidth + 1, [r.left, r.right, innerWidth])
}

const plate = corner()[0]
let seen = await film(() => plate.querySelector('.main').click(), 700, look)
ok('Update changes what is on the plate', seen.at(-1)[0].e === plate && /busy/.test(seen.at(-1)[0].kind), seen.at(-1)[0]?.kind)
ok('and the plate stays where it is, solid', still(seen), seen.map((all) => all.map((x) => [x.solid, x.right, x.bottom])))
ok('it takes its new size bit by bit', far(seen, 'left') < 24 && far(seen, 'top') < 24 && between(seen.map((all) => all[0].left)), seen.map((all) => [all[0].left, all[0].top]))
ok('the words fade in', between(seen.map((all) => all[0].words)), seen.map((all) => all[0].words))
ok('and the old ones are gone', !plate.querySelector('.gone'))
seen = await film(() => {}, 1700, look)
ok('when it goes wrong it says so on the same plate', seen.at(-1)[0]?.e === plate && /bad/.test(seen.at(-1)[0].kind) && still(seen), seen.at(-1).map((x) => x.kind))
fitted('what went wrong')

seen = await film(() => plate.querySelector('.close').click(), 420, look)
const way = seen.filter((all) => all.length).map((all) => all[0])
ok('it goes bit by bit', !corner().length && between(way.map((x) => x.solid)) && far(seen, 'bottom') < 16, way.map((x) => [x.solid, x.bottom]))

// The same thing twice.
const fetchAll = async () => {
  const all = []
  $('.fetches .key').click()
  for (let i = 0; i < 90 && (all.length < 30 || !all.at(-1).length); i++) {
    await new Promise(requestAnimationFrame)
    all.push(look())
  }
  return all.filter((x) => x.length)
}
if ($('.fetches .key')?.checkVisibility()) {
  seen = await fetchAll()
  await z(500)
  ok('one comes up from below', seen[0][0].top > look()[0].top + 4 && far(seen, 'top') < 14, [seen[0][0].top, look()[0].top, far(seen, 'top')])
  ok('and is solid before it is there', seen.some((all) => all[0].solid === 1 && all[0].top > look()[0].top + 1), seen.map((all) => [all[0].solid, all[0].top]))
  await fetchAll()
  await z(400)
  ok('the next one doesn’t pile up', corner().length === 1, corner().length)
}
await clear()
