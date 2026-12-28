import assert from 'node:assert/strict'
import { test } from 'node:test'
import { tree } from './folders.ts'

const show = (paths, shut = []) =>
  tree(paths.map((path) => ({ path })), (folder) => shut.includes(folder)).map((row) => '  '.repeat(row.depth) + (row.folder === undefined ? row.item.path.split('/').filter(Boolean).at(-1) : `${row.name}/ ${row.all.length}`))

test('files are in their folders, and a folder with only one in it shares the row', () => {
  assert.deepEqual(show(['README.md', 'src/pages/cart/Cart.ts', 'src/pages/cart/Pay.ts', 'src/App.ts', 'docs/api/v1/a.md', 'lib/inner/']), [
    'docs/api/v1/ 1', '  a.md', 'lib/ 1', '  inner', 'src/ 3', '  pages/cart/ 2', '    Cart.ts', '    Pay.ts', '  App.ts', 'README.md',
  ])
})

test('a folder that is shut still counts what is in it', () => {
  assert.deepEqual(show(['a/b/1', 'a/2', 'c/3'], ['a', 'c']), ['a/ 2', 'c/ 1'])
  assert.deepEqual(show([]), [])
})
