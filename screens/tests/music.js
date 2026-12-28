// The player: a record without music stands still, and every part of the red key is the red key.
await z(500)
const open = async () => {
    $('nav .deck').click()
    await z(1200)
  },
  turns = () => D().querySelector('.disc').getAnimations({ subtree: true }).filter((a) => a.effect.getTiming().iterations === Infinity).map((a) => a.playState)
await open()
ok('it stands still when it opens', turns().length === 1 && turns()[0] === 'paused', turns())
fit('music')
const key = D().querySelector('.deck .key'),
  r = key.getBoundingClientRect(),
  missed = []
for (const x of [0.12, 0.5, 0.88])
  for (const y of [0.12, 0.5, 0.88]) {
    const hit = document.elementFromPoint(r.left + r.width * x, r.top + r.height * y)
    if (!key.contains(hit)) missed.push([x, y, hit?.className?.baseVal ?? hit?.className])
  }
// Its corners are round, so only the middle and the sides have to count.
ok('all of the red key is there to press', !missed.filter(([x, y]) => x === 0.5 || y === 0.5).length && missed.every((m) => !/disc|vinyl/.test(m[2])), missed)
ok('no order has a light before you chose one', !D().querySelector('.order[aria-pressed=true]'), D().querySelector('.order[aria-pressed=true]')?.title)
await close()
