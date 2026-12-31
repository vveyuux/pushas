import assert from 'node:assert/strict'
import { test } from 'node:test'
import { inLine, put } from './order.ts'

const repos = [
  { path: 'a', tags: ['later'] },
  { path: 'b', tags: [] },
  { path: 'c', tags: ['later', 'client'] },
  { path: 'd', tags: ['client'] },
]
const how = { mine: ['c', 'gone', 'a'], latest: { a: 5, c: 9 }, tags: ['client', 'later'] }
const line = (by) => inLine(repos, by, how).map((r) => r.path).join('')

test('repos in line, and those that are alike by name', () => {
  assert.equal(line('name'), 'abcd')
  assert.equal(line('mine'), 'cabd') // a new one doesn't push yours down
  assert.equal(line('latest'), 'cabd')
  assert.equal(line('tag'), 'cdab') // the first of its tags counts, without one it is last
})

test('one goes to the place of another, also when some between them are not on screen', () => {
  assert.equal(put([...'abcd'], 'a', 'c', true).join(''), 'bcad')
  assert.equal(put([...'abcd'], 'd', 'b', false).join(''), 'adbc')
})
