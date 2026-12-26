import assert from 'node:assert/strict'
import test from 'node:test'
import { short, spell } from './glyphs.ts'

test('any account label becomes a word the dots can draw', () => {
  assert.equal(short('Work'), 'WORK')
  assert.equal(short('my-work'), 'MY WORK')
  assert.equal(short('Client with a very long name'), 'CLIENT')
  assert.equal(short('Maintenance'), 'MAINTENAN')
  assert.equal(short('  a & b  '), 'A B')
  assert.equal(short('งาน'), 'YOU') // no letters to draw
  for (const label of ['Work', 'x@y.z', 'a/b', '100%']) assert.ok(spell(short(label)).dots.length)
})
