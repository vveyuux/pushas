import assert from 'node:assert/strict'
import { test } from 'node:test'
import { around, changed, columns, lines, pairs } from './diff.ts'

const hunk = (text, old = 1, now = 1) => ({ id: 'x', old, new: now, title: '', text })

test('lines have the numbers of both sides and know what they replaced', () => {
  const all = lines([hunk(' a\n-b\n-c\n+B\n d\n+e\n', 10, 20)])
  assert.deepEqual(all.map((l) => [l.sort, l.old, l.new]), [['@', 10, 20], [' ', 10, 20], ['-', 11, undefined], ['-', 12, undefined], ['+', undefined, 21], [' ', 13, 22], ['+', undefined, 23]])
  assert.deepEqual(all.map((l) => l.mate), [undefined, undefined, 'B', undefined, 'b', undefined, undefined])
  assert.deepEqual(lines([hunk('-a\r\n\\ No newline at end of file\n')]).map((l) => l.text), ['', 'a', ' No newline at end of file'])
})

test('a hunk keeps its keys when the one before it goes', () => {
  const keys = (hunks) => lines(hunks).map((l) => l.key)
  const [one, two] = [hunk('-a\n+b\n', 1, 1), hunk('-a\n+c\n', 9, 9)]
  assert.deepEqual(keys([one, two]).slice(3), keys([{ ...two, new: 8 }]))
  assert.equal(new Set(keys([one, one])).size, 6)
})

test('only the words that changed stand out', () => {
  const cut = (a, b) => { const at = changed(a, b); return at && a.slice(...at) }
  assert.equal(cut('const total = sum(items)', 'const amount = sum(items)'), 'total')
  assert.equal(cut('const amount = sum(items)', 'const total = sum(items)'), 'amount')
  assert.equal(cut('return a', 'return a + b'), '')
  assert.equal(cut('return a + b', 'return a'), ' + b')
  assert.equal(cut('foo()', 'something else'), null)
  assert.equal(cut('ร้านกาแฟเปิดแล้ว ราคา 50', 'ร้านกาแฟเปิดแล้ว ราคา 60'), '50')
})

test('columns count tabs and wide signs', () => {
  assert.equal(columns('\ta'), 5)
  assert.equal(columns('ab\tc'), 5)
  assert.equal(columns('日本'), 4)
})

test('what both sides share is only shown near a clash', () => {
  const same = { same: Array.from({ length: 20 }, (_, i) => `${i}\n`).join('') }
  const clash = { ours: 'a\n', base: null, theirs: 'b\n' }
  const [first, , middle, , last] = around([same, clash, same, clash, same])
  assert.deepEqual([first.top.length, first.left, first.end], [0, 17, ['17', '18', '19']])
  assert.deepEqual([middle.top, middle.left, middle.end.length], [['0', '1', '2'], 14, 3])
  assert.deepEqual([last.top.length, last.left, last.end.length], [3, 17, 0])
  assert.deepEqual(around([{ same: 'x\n' }, clash])[0], { top: ['x'], left: 0, end: [] })
})

test('side by side, what came stands next to what went', () => {
  const show = (text) => pairs(lines([hunk(text)])).map((row) => [row.left?.sort, row.right?.sort].map((s) => s ?? '.').join('')).join(' ')
  assert.equal(show(' a\n-b\n-c\n+B\n d\n+e\n'), '@@    -+ -.    .+')
  assert.equal(show('-a\n+b\n-c\n+d\n'), '@@ -+ -+')
  assert.equal(show(' a\n-b\n\\ No newline\n+b\n+c\n'), '@@    -+ \\+')
})
