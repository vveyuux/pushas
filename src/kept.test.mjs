import assert from 'node:assert/strict'
import { readdirSync, readFileSync } from 'node:fs'
import { test } from 'node:test'

test('no two files keep something else under the same name', () => {
  const owner = {}
  for (const file of readdirSync(import.meta.dirname).filter((name) => /\.(ts|svelte)$/.test(name))) {
    for (const [, key] of readFileSync(`${import.meta.dirname}/${file}`, 'utf8').matchAll(/localStorage\.setItem\('([^']+)'/g)) {
      assert.equal(owner[key] ?? file, file, `${key} is written in ${owner[key]} and in ${file}`)
      owner[key] = file
    }
  }
  assert.ok(owner.order && owner['repo-order'])
})
