import assert from 'node:assert/strict'
import test from 'node:test'
import { cut, excerpt, history, lay, readRefs } from './graph.ts'

const c = (id, ...parents) => ({ id, parents })

test('a branch gets its own lane and gives it back after the merge', () => {
  //   merge ─ side ─┐
  //   main ─────── base ─ (older than the list)
  const { lanes, branches, edges } = lay([c('merge', 'main', 'side'), c('side', 'base'), c('main', 'base'), c('base', 'old')])
  assert.deepEqual(lanes, [0, 1, 0, 0])
  assert.deepEqual(branches, [0, 1, 0, 0])
  assert.deepEqual(edges, [
    { from: 0, to: 2, a: 0, via: 0, b: 0, branch: 0 },
    { from: 0, to: 1, a: 0, via: 1, b: 1, branch: 1 },
    { from: 1, to: 3, a: 1, via: 1, b: 0, branch: 1 },
    { from: 2, to: 3, a: 0, via: 0, b: 0, branch: 0 },
    { from: 3, to: 4, a: 0, via: 0, b: 0, branch: 0 },
  ])
  // A second branch after the first one ended uses the same lane again, but it is another branch.
  const twice = lay([c('a', 'b', 'x'), c('x', 'b'), c('b', 'd', 'y'), c('y', 'd'), c('d')])
  assert.deepEqual([twice.lanes, twice.branches], [[0, 1, 0, 1, 0], [0, 1, 0, 2, 0]])
  assert.equal(lay([]).edges.length, 0)
  // The current branch keeps the first lane, also when another one has the newest commit.
  const late = lay([c('new', 'base'), c('head', 'base'), c('base')], 'head')
  assert.deepEqual([late.lanes, late.branches], [[1, 0, 0], [1, 0, 0]])
})

test('older commits do not move the ones above them', () => {
  const many = Array.from({ length: 400 }, (_, i) => c(`${i}`, `${i + 1 + ((i * 7) % 5)}`, ...(i % 3 ? [] : [`${i + 6 + ((i * 11) % 9)}`])))
  const [some, all] = [lay(many.slice(0, 250)), lay(many)]
  assert.deepEqual([some.lanes, some.branches], [all.lanes.slice(0, 250), all.branches.slice(0, 250)])
})

test('lines never cross a commit of another branch', () => {
  // Busy history: every commit has a parent close by and sometimes a second one further down.
  const many = Array.from({ length: 400 }, (_, i) => c(`${i}`, `${i + 1 + ((i * 7) % 5)}`, ...(i % 3 ? [] : [`${i + 6 + ((i * 11) % 9)}`])))
  const { lanes, edges } = lay(many)
  for (const e of edges) for (let row = e.from + 1; row < Math.min(e.to, 400); row++) assert.notEqual(lanes[row], e.via, `row ${row}`)
})

test('refs keep their kind and drop the remote HEAD', () => {
  assert.deepEqual(readRefs('HEAD -> refs/heads/main, tag: refs/tags/v1, refs/remotes/origin/main, refs/remotes/origin/feat/main, refs/remotes/origin/HEAD'), [
    { name: 'main', kind: 'branch' },
    { name: 'v1', kind: 'tag' },
    { name: 'origin/feat/main', kind: 'remote' },
  ])
  assert.deepEqual(readRefs('HEAD'), [{ name: 'HEAD', kind: 'head' }])
  assert.deepEqual(readRefs(''), [])
})

test('history follows every parent and leaves other branches out', () => {
  const all = [c('other', 'base'), c('head', 'main', 'side'), c('side', 'base'), c('main', 'base'), c('base', 'old')]
  assert.deepEqual(history(all, 'head').map((x) => x.id), ['head', 'side', 'main', 'base'])
})

test('search words are cut out of a text whatever they contain', () => {
  assert.deepEqual(cut('Fix (a+b) in fix', ['fix', '(a+b)']), [
    { text: 'Fix', hit: true },
    { text: ' ', hit: false },
    { text: '(a+b)', hit: true },
    { text: ' in ', hit: false },
    { text: 'fix', hit: true },
  ])
  assert.deepEqual(cut('same', []), [{ text: 'same', hit: false }])
})

test('an excerpt shows the word with some text around it', () => {
  assert.equal(excerpt('Short\n\nTimeout fix', 'timeout'), 'Short Timeout fix')
  const long = `${'a'.repeat(50)} the TIMEOUT was ${'b'.repeat(90)}`
  assert.match(excerpt(long, 'timeout'), /^…a+ the TIMEOUT was b+…$/)
  assert.equal(excerpt('nothing', 'timeout'), '')
})
