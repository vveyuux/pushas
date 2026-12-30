// Hundreds of repos: those out of sight are empty until you come near them, and nobody sees that.
const inner = __TAURI_INTERNALS__.invoke
__TAURI_INTERNALS__.invoke = async (c, a) => {
  const said = await inner(c, a)
  if (c === 'load') for (let i = 0; i < 300; i++) said.repos.push({ ...said.repos[i % 10], path: '/Users/ann/code/more/' + i, name: 'repo-' + i, inside: [], problem: null, tags: i === 250 ? ['client'] : [] })
  return said
}
await back(1500)
const box = innerWidth > 820 ? $('.list') : $('.cards'),
  rows = () => $$('.list .item'),
  empty = () => rows().filter((e) => !e.hidden && !e.querySelector('strong')).length,
  // What is in the window now.
  bare = () => {
    const { top, bottom } = box.getBoundingClientRect()
    return rows().filter((e) => !e.hidden && ((r) => r.bottom > top && r.top < bottom)(e.getBoundingClientRect()) && !e.querySelector('strong')).length
  }
ok('they are all there, and most are empty', rows().length === 310 && empty() > 200, [rows().length, empty()])
ok('but none that you see', !bare(), bare())
for (let i = 1; i <= 12; i++) {
  box.scrollTop += 400
  await new Promise(requestAnimationFrame)
  await new Promise(requestAnimationFrame)
  if (bare()) ok('they come before you do', false, [i, bare()])
}
box.scrollTop = box.scrollHeight
await z(300)
ok('also at the end', !bare() && !!rows().at(-1).querySelector('strong'), bare())
{
  const seen = await film(() => type($('header .field'), 'repo-20'), 250, bare)
  ok('what you look for is there in the first frame', seen.every((n) => !n) && rows().filter((e) => !e.hidden).length === 11, seen)
  type($('header .field'), '')
  await z(200)
}
{
  const seen = await film(() => $$('.shelf .line .sticker').find((e) => e.textContent.includes('client')).click(), 250, bare)
  ok('and so is a far one with a tag', seen.every((n) => !n) && rows().some((e) => !e.hidden && e.querySelector('strong')?.textContent === 'repo-250'), seen)
}
for (const i of [1, 2, 0]) {
  $$('.switch input')[i].click()
  await z(300)
  ok('every layout has them, ' + i, !bare(), bare())
}
