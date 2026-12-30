// pnpm screens [name…] : opens the app in the WebView of a Mac with a mock in the place of Rust, and
// checks every window in three sizes and both languages. Needs macOS and the command line tools of Xcode.
import { execFile, execFileSync } from 'node:child_process'
import { mkdirSync, readdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs'
import { availableParallelism } from 'node:os'
import { join } from 'node:path'
import { build, preview } from 'vite'
import { th } from '../src/th.ts'

const here = import.meta.dirname
const out = join(here, '../node_modules/.cache/screens')
const read = (path) => readFileSync(join(here, path), 'utf8')
const sizes = [
  ['1120', '820', 'dark', 'en'],
  ['760', '800', 'light', 'th'],
  ['400', '760', 'light', 'en'],
]

const only = process.argv.slice(2)
const names = readdirSync(join(here, 'tests')).map((file) => file.slice(0, -3))
for (const name of only) if (!names.includes(name)) throw Error(`No check named ${name}. There are: ${names.join(', ')}`)

rmSync(out, { recursive: true, force: true })
mkdirSync(out, { recursive: true })
execFileSync('swiftc', ['-O', join(here, 'window.swift'), '-o', join(out, 'window')], { stdio: 'inherit' })
await build({ logLevel: 'error', build: { outDir: join(out, 'dist') } })
const server = await preview({ logLevel: 'error', build: { outDir: join(out, 'dist') }, preview: { port: 0, open: false } })
const url = server.resolvedUrls.local[0]

const { version } = JSON.parse(read('../package.json'))
for (const language of ['en', 'th']) {
  const known = { __version: version, __language: language, __th: language === 'th' ? th : null, __err: [] }
  const errors = `addEventListener('error',e=>__err.push(e.message));addEventListener('unhandledrejection',e=>__err.push(String(e.reason)));`
  const mock = readdirSync(join(here, 'mock')).sort().map((file) => read(`mock/${file}`))
  writeFileSync(join(out, `${language}.js`), [`Object.assign(window,${JSON.stringify(known)});${errors}`, ...mock].join('\n;'))
}
const help = read('help.js')
for (const name of names) {
  // A window that is gone must not keep the page from being pressed.
  const free = `await z(400);if(!$('dialog')){let heard;addEventListener('click',()=>heard=true,{once:true});$('.shell').click();ok('the page can be pressed again',heard&&($('.shell').inert===$('.shell').matches('.away')))}`
  const end = `${free}\nok('no errors',!__err.length,__err);return out.join('\\n')`
  writeFileSync(join(out, `${name}.js`), `${help}\ntry{\n${read(`tests/${name}.js`)}\n}catch(e){out.push('THROW '+e.message)}\n${end}`)
}

const check = ({ name, size: [width, height, theme, language] }) =>
  new Promise((done) => {
    const label = `${name} ${width}x${height} ${theme} ${language}`
    const paths = [`${language}.js`, `${label.replaceAll(' ', '-')}.png`, `${name}.js`].map((file) => join(out, file))
    execFile(join(out, 'window'), [url, width, height, theme, ...paths], { timeout: 150_000 }, (error, said) => {
      const lines = said.trim().split('\n')
      const bad = lines.filter((line) => /^(FAIL|THROW) /.test(line))
      if (error || !lines[0]) bad.push(`THROW no answer ${error?.message ?? ''}`)
      done({ label, bad, good: lines.filter((line) => line.startsWith('ok ')).length })
    })
  })

// Those that go through every window take the longest, so they begin first.
const long = (name) => /tour\(/.test(read(`tests/${name}.js`))
names.sort((a, b) => long(b) - long(a))
const jobs = names.filter((name) => !only.length || only.includes(name)).flatMap((name) => sizes.map((size) => ({ name, size })))
const again = []
let good = 0
let failed = 0
const waiting = [...jobs]
async function worker() {
  for (let job = waiting.shift(); job; job = waiting.shift()) {
    const { label, bad, ...rest } = await check(job)
    if (bad.length) again.push(job)
    else good += rest.good
    console.log(bad.length ? `?  ${label}\n     ${bad.join('\n     ')}` : `ok ${label}`)
  }
}
await Promise.all(Array.from({ length: Math.min(10, 2 * availableParallelism()) }, worker))
// The checks wait for animations, and a busy computer can be late. What fails once more, by itself, is wrong.
for (const job of again) {
  const { label, bad, ...rest } = await check(job)
  good += rest.good
  failed += bad.length
  console.log(bad.length ? `FAIL ${label}\n     ${bad.join('\n     ')}` : `ok ${label}, the second time`)
}
console.log(`${jobs.length} runs, ${good} checks passed, ${failed} failed${failed ? `. Pictures are in ${out}` : ''}`)
await server.close()
process.exit(failed ? 1 : 0)
