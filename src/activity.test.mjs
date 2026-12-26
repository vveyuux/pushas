import assert from 'node:assert/strict'
import test from 'node:test'
import { sortCommits, strays } from './activity.ts'

test('commits count for the account of their repo, or as wrong, or as none', () => {
  const accounts = [{ id: 'work', email: 'Work@example.com' }, { id: 'home', email: 'home@example.com' }]
  const day = { 'work@example.com': 2, 'home@example.com': 1 }
  const commits = { '/a': { '2026-12-25': day }, '/b': { '2026-12-25': day }, '/gone': { '2026-12-25': day } }
  const sorted = (a, b) => sortCommits(commits, [{ path: '/a', account: a }, { path: '/b', account: b }, { path: '/new', account: a }], accounts)

  assert.deepEqual(sorted('work', null), { '2026-12-25': { work: 2, wrong: 1, none: 3 } })
  assert.deepEqual(sorted('work', 'home'), { '2026-12-25': { work: 2, wrong: 3, home: 1 } })
})

test('strays are the repos with a wrong commit since a day', () => {
  const accounts = [{ id: 'work', email: 'Work@example.com' }]
  const commits = { '/old': { '2026-11-01': { 'x@example.com': 1 } }, '/new': { '2026-12-25': { 'x@example.com': 1 } }, '/right': { '2026-12-25': { 'work@example.com': 1 } }, '/none': { '2026-12-25': { 'x@example.com': 1 } } }
  const repos = ['/old', '/new', '/right', '/none', '/empty'].map((path) => ({ path, account: path === '/none' ? null : 'work' }))
  const found = (since) => strays(commits, repos, accounts, since).map((r) => r.path)
  assert.deepEqual(found('2026-11-26'), ['/new'])
  assert.deepEqual(found(''), ['/old', '/new'])
})
