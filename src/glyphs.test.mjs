import assert from 'node:assert/strict'
import test from 'node:test'
import { renewed, short, spell } from './glyphs.ts'

test('any account label becomes a word the dots can draw', () => {
  assert.equal(short('Work'), 'WORK')
  assert.equal(short('my-work'), 'MY WORK')
  assert.equal(short('Client with a very long name'), 'CLIENT')
  assert.equal(short('Maintenance'), 'MAINTENAN')
  assert.equal(short('  a & b  '), 'A B')
  assert.equal(short('งาน'), 'YOU') // no letters to draw
  for (const label of ['Work', 'x@y.z', 'a/b', '100%']) assert.ok(spell(short(label)).dots.length)
})

test('only the numbers of a version that changed are lit', () => {
  const at = (version, old) => [...renewed(version, old)].filter((column) => column % 6 === 0).map((column) => column / 6)
  assert.deepEqual(at('0.8.0', '0.7.0'), [2])
  assert.deepEqual(at('0.8.0', '0.5.4'), [2, 4])
  assert.deepEqual(at('0.10.0', '0.9.0'), [2, 3])
  assert.deepEqual(at('1.0.0', '0.12.3'), [0, 2, 4])
})
