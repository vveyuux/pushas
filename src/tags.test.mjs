import assert from 'node:assert/strict'
import { test } from 'node:test'
import { fresh, hues, paint } from './color.ts'
import { few, group, inOrder, plus } from './tags.ts'

const repos = [
  { path: 'a', tags: ['client', 'shop'] },
  { path: 'b', tags: ['client'] },
  { path: 'c', tags: ['Later'] },
  { path: 'd', tags: [] },
]

test('a new tag goes on the chosen repos, and the others stay out of it', () => {
  assert.deepEqual(group(repos, '', 'app', ['a', 'd']), { a: ['client', 'shop', 'app'], d: ['app'] })
})

test('another name and other repos', () => {
  assert.deepEqual(group(repos, 'client', 'Customer', ['a', 'c']), { a: ['Customer', 'shop'], b: [], c: ['Later', 'Customer'] })
  assert.deepEqual(group(repos, 'client', 'Client', ['a', 'b']), { a: ['Client', 'shop'], b: ['Client'] }, 'only its capitals')
})

test('two tags become one, without losing a repo', () => {
  assert.deepEqual(group(repos, 'client', 'Later', ['a', 'b']), { a: ['Later', 'shop'], b: ['Later'] })
})

test('nothing changes when nothing changes', () => {
  assert.deepEqual(group(repos, 'client', 'client', ['a', 'b']), {})
})

test('the next tag has a color of its own as long as there is one', () => {
  assert.equal(fresh([]), paint(hues[0], 6))
  assert.equal(fresh([paint(hues[0], 2)]), paint(hues[1], 6))
  assert.equal(fresh([...hues, hues[0]].map((hue) => paint(hue, 6))), paint(hues[1], 6))
})

test('your order first, then the most used', () => {
  assert.deepEqual(inOrder(['Later', 'client', 'new', 'shop'], ['shop', 'gone'], repos), ['shop', 'client', 'Later', 'new'])
})

test('a row shows three, and always the one you look at', () => {
  const all = ['a', 'b', 'c', 'd', 'e']
  assert.deepEqual([few(all), few(all, 'b'), few(all, 'e'), few(['a'], 'x')], [['a', 'b', 'c'], ['a', 'b', 'c'], ['a', 'b', 'e'], ['a']])
  assert.deepEqual([plus(['a'], 'x'), plus(all, 'x')], [['a', 'x'], ['a', 'b', 'x', 'c', 'd', 'e']])
})
