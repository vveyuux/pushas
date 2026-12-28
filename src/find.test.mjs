import assert from 'node:assert/strict'
import { test } from 'node:test'
import { find, pieces } from './find.ts'

const all = ['Open in the terminal', 'Push', 'Force push…', 'New branch', 'feature/push-later', 'Where you were'].map((label) => ({ label, also: label.startsWith('feature') ? 'Branch' : '' }))
const labels = (question) => find(all, question).map((it) => it.label)

test('the best comes first, and every word has to be there', () => {
  assert.deepEqual(labels('push'), ['Push', 'Force push…', 'feature/push-later'])
  assert.deepEqual(labels('  '), all.map((it) => it.label))
  assert.deepEqual(labels('BRANCH'), ['New branch', 'feature/push-later'])
  assert.deepEqual(labels('branch later'), ['feature/push-later'])
  assert.deepEqual(labels('ush'), ['Push', 'Force push…', 'feature/push-later'])
  assert.deepEqual(labels('push nothing'), [])
})

test('signs in a question are only signs', () => {
  assert.deepEqual(labels('push…'), ['Force push…'])
  for (const odd of ['(', '[a', '*', '\\', 'a|b', '…', '-', '/', '^$', '\\u']) assert.doesNotThrow(() => (find(all, odd), pieces('a (b) [a] *\\', odd)), odd)
  assert.deepEqual(find([{ label: 'fix (old)', also: '' }], '(old').length, 1)
})

test('shows what was asked for', () => {
  assert.deepEqual(pieces('Force push…', 'PUSH').filter((p) => p.hit).map((p) => p.part), ['push'])
  assert.deepEqual(pieces('Force push…', 'e f').filter((p) => p.hit).map((p) => p.part), ['F', 'e'])
  assert.equal(pieces('ลบ branch ทิ้ง', 'ทิ้ง').map((p) => p.part).join(''), 'ลบ branch ทิ้ง')
  assert.deepEqual(pieces('a', ' '), [{ part: 'a', hit: false }])
})
