import assert from 'node:assert/strict'
import test from 'node:test'
import { sortCommits, strangers, tally } from './activity.ts'

test('commits count for the account of their repo, or as wrong, or as none', () => {
  const accounts = [{ id: 'work', email: 'Work@example.com' }, { id: 'home', email: 'home@example.com' }]
  const day = { 'work@example.com': 2, 'home@example.com': 1 }
  const commits = { '/a': { '2026-12-25': day }, '/b': { '2026-12-25': day }, '/gone': { '2026-12-25': day } }
  const sorted = (a, b) => sortCommits(commits, [{ path: '/a', account: a }, { path: '/b', account: b }, { path: '/new', account: a }], accounts)

  assert.deepEqual(sorted('work', null), { '2026-12-25': { work: 2, wrong: 1, none: 3 } })
  assert.deepEqual(sorted('work', 'home'), { '2026-12-25': { work: 2, wrong: 3, home: 1 } })
})

test('the tally of all time counts your emails in repos with an account', () => {
  const accounts = [{ id: 'work', email: 'Work@example.com' }]
  const past = { '/a': { 'work@example.com': [9, 1], 'old@example.com': [5, 2], 'x@example.com': [7, 7] }, '/right': { 'work@example.com': [4, 0] }, '/none': { 'old@example.com': [3, 3] } }
  const repos = ['/a', '/right', '/none', '/empty'].map((path) => ({ path, account: path === '/none' ? null : 'work' }))
  const own = new Set(['work@example.com', 'old@example.com'])
  assert.deepEqual(tally(past, repos, accounts, own), { repos: 3, commits: 18, fix: 2, pushed: 3, wrong: { '/a': { fix: 2, pushed: 3 } } })
})

test('strangers are emails with your name that still need an answer', () => {
  const past = { '/a': { 'me@x.example': [9, 0], 'old@x.example': [2, 0], 'mac.local': [3, 0] }, '/b': { 'old@x.example': [2, 1], 'no@x.example': [8, 0] } }
  assert.deepEqual(strangers(past, new Set(['me@x.example']), { 'no@x.example': false }), [{ email: 'old@x.example', count: 4 }, { email: 'mac.local', count: 3 }])
})
