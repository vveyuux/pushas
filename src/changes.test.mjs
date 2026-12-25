import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import test from 'node:test'
import { changes } from './changes.ts'

test('the newest entry is the version of the app, everywhere it is written', () => {
  const read = (path) => readFileSync(new URL(`../${path}`, import.meta.url), 'utf8')
  const { version } = changes[0]
  assert.equal(JSON.parse(read('package.json')).version, version)
  assert.equal(JSON.parse(read('src-tauri/tauri.conf.json')).version, version)
  assert.match(read('src-tauri/Cargo.toml'), new RegExp(`^version = "${version}"$`, 'm'))
})
