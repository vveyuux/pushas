// What leaves the list has no paper in its folder any more. Its git is still lit.
const row = () => $$('.tool.remove').filter((e) => e.offsetParent)
const seen = (s) => {
  const e = D().querySelector(s)
  return getComputedStyle(e).visibility === 'hidden' ? 0 : +getComputedStyle(e).opacity
}
const still = matchMedia('(prefers-reduced-motion: reduce)').matches
row()[0].click()
await z(60)
if (!still) {
  const way = await film(() => {}, 1500, () => seen('.stage .paper'))
  ok('the paper goes down into the folder, once you saw it', way[0] === 1 && between(way), way)
}
ok('and is gone', seen('.stage .paper') === 0 && seen('.stage .shade') === 0)
ok('the folder and its git stay', seen('.stage .folder') === 1 && !!D().querySelector('.stage .socket.on .commit') && D().querySelectorAll('.stage .trail')[0].matches('.on') && !D().querySelectorAll('.stage .trail')[1].matches('.on'))
fits('remove')
D().querySelectorAll('.ways input')[2].click()
await z(500)
ok('the whole folder goes too', seen('.stage .folder') < 0.5)
D().querySelectorAll('.ways input')[0].click()
await z(500)
ok('and is back', seen('.stage .folder') === 1 && seen('.stage .paper') === 0)
await close()
ok('nothing is taken off', !D() && !F.calls.some((c) => c[0] === 'remove_repo'))
