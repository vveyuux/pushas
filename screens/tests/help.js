// Every topic of How it works has a picture that moves and fits, and its button leads somewhere.
const open = async () => {
  await __menu('help')
  await z(900)
}
const topics = () => [...D().querySelectorAll('nav button')]
const drawn = () => {
  const canvas = D().querySelector('canvas'),
    { data } = canvas.getContext('2d').getImageData(0, 0, canvas.width, canvas.height)
  let on = 0
  for (let i = 3; i < data.length; i += 4) on += data[i] > 0
  return on / (data.length / 4)
}
await open()
const count = topics().length
ok('all topics', count === 44, count)
for (let i = 0; i < count; i++) {
  topics()[i].click()
  await z(600)
  const name = topics()[i].innerText.trim()
  ok(name + ' is drawn', drawn() > 0.002, drawn())
  ok(name + ' has its words', D().querySelector('h3').innerText.trim() === name && D().querySelectorAll('.answer p').length > 1)
  const box = D().querySelector('.page').getBoundingClientRect()
  ok(name + ' fits', [...D().querySelectorAll('.page *')].every((e) => e.getBoundingClientRect().right <= box.right + 1))
}
fit('help')
for (const [i, id] of [
  [-3, 'move'],
  [-7, 'keys'],
  [-6, 'shim'],
]) {
  if (!D()) await open()
  topics().at(i).click()
  await z(400)
  const button = [...D().querySelectorAll('.answer .button')].at(-1)
  ok('a button for ' + id, !!button)
  await press(button, 1000)
  ok(id + ' opens', D()?.getAttribute('aria-labelledby') === id + '-title', D()?.getAttribute('aria-labelledby'))
  await esc()
}
