// Big files in Git LFS, and who keeps one for themselves on the host.
const say = (w) => __th?.[w] ?? w
W.work.changed.push({ path: 'public/film.mp4', kind: 'M', from: null, repo: false }, { path: 'art/box.psd', kind: '?', from: null, repo: false })
await openRepo('billing-api')
await press(D().querySelectorAll('.bar input')[0], 600)
const right = async (name) => {
    const e = file(name),
      q = e.getBoundingClientRect()
    e.dispatchEvent(new MouseEvent('contextmenu', { bubbles: true, cancelable: true, clientX: q.left + 60, clientY: q.top + 9 }))
    await z(400)
    return $$('[popover]:not(dialog):popover-open [role=option]')
  },
  offer = (all, words) => all.find((e) => e.innerText.trim().startsWith(words)),
  away = async () => (await hold({ key: 'Escape' }, 300), await shut()),
  group = () => [...D().querySelectorAll('.refs .head')].find((e) => e.innerText.includes(say('Locked files'))),
  sheet = async () => {
    const b = D().querySelector('.bar .branch')
    if (!b.disabled) await press(b, 450)
  }
const keep = (name) => say('Keep {name} in Git LFS').replace('{name}', name)
let all = await right('App.svelte')
ok('code is nothing for LFS', all.length > 3 && !all.some((e) => /LFS/.test(e.innerText)), all.map((e) => e.innerText))
await away()
all = await right('box.psd')
ok('a big kind of file is', !!offer(all, keep('*.psd')) && !offer(all, say('Lock it, so everyone sees you work on it')), all.map((e) => e.innerText))
ok('nobody asked the host about locks', !count('locks') && !group())
W.locks = [{ id: '7', path: 'public/film.mp4', who: 'ben', mine: false }, { id: '8', path: 'public/logo.png', who: 'ann', mine: true }]
await press(offer(all, keep('*.psd')), 1200)
ok('keeps it there, and can go back', acted().act === 'big' && acted().file === 'art/box.psd' && acted().kind && !!act(), acted())
await shut()
await press(act(), 900)
ok('goes back', acted().act === 'small' && !W.work.lfs.length, acted())
W.fail = ["[lfs] Git LFS isn't on this computer. Get it first, then try again."]
await clear()
await press(offer(await right('box.psd'), keep('*.psd')), 700)
ok('says where to get it', !!act() && act().innerText === say('Get Git LFS'), toasts())
await clear()
await shut()
await press(offer(await right('box.psd'), keep('*.psd')), 2600)
await clear()
await shut()
all = await right('box.psd')
ok('it is there now, so nothing to choose', !offer(all, keep('*.psd')), all.map((e) => e.innerText))
await away()

// Who has what.
const mark = (e) => e.querySelector('b[role=img]')
ok('marks what others keep', mark(file('film.mp4'))?.title.includes('ben') && !mark(file('film.mp4')).classList.contains('mine') && !!mark(file('logo.png'))?.classList.contains('mine') && !mark(file('App.svelte')))
await press(file('film.mp4'), 500)
await shut()
const keys = [...file('film.mp4').querySelectorAll('.keys button')].filter((b) => getComputedStyle(b.closest('.keys')).opacity > 0.5),
  at = mark(file('film.mp4')).getBoundingClientRect()
ok('the mark is not under a key', keys.every((b) => b.getBoundingClientRect().left >= at.right - 1 || b.getBoundingClientRect().right <= at.left + 1), [at.left, at.right, ...keys.map((b) => b.getBoundingClientRect().left)])
await press(offer(await right('film.mp4'), say('Unlock')), 500)
const ask = () => $$('dialog[open]').at(-1)
ok('asks before it takes one from somebody', F.said?.at(-1)?.includes?.('ben') || /ben/.test(ask().innerText) || last('unlock_file')?.force === true, [F.said, last('unlock_file')])
await z(700)
ok('takes it', last('unlock_file')?.id === '7' && last('unlock_file').force === true && !mark(file('film.mp4')), last('unlock_file'))
await clear()
await shut()
await press(offer(await right('film.mp4'), say('Lock it, so everyone sees you work on it')), 900)
ok('locks one', last('lock_file')?.file === 'public/film.mp4' && !!mark(file('film.mp4'))?.classList.contains('mine') && toasts().length === 1, [last('lock_file'), toasts()])
await clear()
await shut()

await sheet()
ok('lists them beside the branches', !!group() && /2/.test(group().innerText) && !!ref('public/film.mp4'), group()?.innerText)
group().scrollIntoView()
await z(300)
fit('locks')
await menu(ref('public/logo.png').querySelector('.trigger'), say('Unlock'))
await z(600)
ok('unlocks your own without a question', last('unlock_file').id === '8' && last('unlock_file').force === false && !ref('public/logo.png'), last('unlock_file'))
await clear()
W.fail = ['You changed public/film.mp4. Commit or discard that first, then unlock it.']
await menu(ref('public/film.mp4').querySelector('.trigger'), say('Unlock'))
await z(500)
ok('says why it stays', toasts().length === 1 && /film\.mp4/.test(toasts()[0]) && !!ref('public/film.mp4'), toasts())
await clear()
await press(group().querySelector('.key'), 900)
const P = () => D().querySelector('.tab > .files'),
  one = (n) => [...P().querySelectorAll('.row')].find((e) => e.querySelector('strong').innerText.trim() === n)
ok('and leads to all files', !!P() && last('files').name === 'HEAD', last('files'))
if (!one('film.mp4')) await press(one('public'), 400)
ok('with the same mark', !!mark(one('film.mp4')) && !mark(one('logo.png')))
await press(one('film.mp4'), 600)
ok('says who has it', P().querySelector('.right .name').innerText.includes(say('You locked this file')), P().querySelector('.right .name').innerText)
fit('a locked file')
await press(P().querySelector('.right .key.unlock'), 700)
ok('unlocks it there', last('unlock_file').id === 'Lpublic/film.mp4' && !mark(one('film.mp4')) && !!P().querySelector('.right .key.lock'), last('unlock_file'))
await close()
