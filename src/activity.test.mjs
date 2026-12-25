import assert from 'node:assert/strict'
import test from 'node:test'
import { sortCommits } from './activity.ts'

test('commits count for the account of their repo, or as wrong, or as none', () => {
  const accounts = [{ id: 'work', email: 'Work@example.com' }, { id: 'home', email: 'home@example.com' }]
  const day = { 'work@example.com': 2, 'home@example.com': 1 }
  const commits = { '/a': { '2026-12-25': day }, '/b': { '2026-12-25': day }, '/gone': { '2026-12-25': day } }
  const sorted = (a, b) => sortCommits(commits, [{ path: '/a', account: a }, { path: '/b', account: b }, { path: '/new', account: a }], accounts)

  assert.deepEqual(sorted('work', null), { '2026-12-25': { work: 2, wrong: 1, none: 3 } })
  assert.deepEqual(sorted('work', 'home'), { '2026-12-25': { work: 2, wrong: 3, home: 1 } })
})
