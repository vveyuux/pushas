import assert from 'node:assert/strict'
import test from 'node:test'
import { pieces, reads } from './syntax.ts'

const show = (file, line, hit) => pieces(line, reads(file), hit).map((p) => (p.kind || p.hit ? `[${p.kind}${p.hit ? '*' : ''} ${p.text}]` : p.text)).join('')

test('code gets its colors by the kind of file', () => {
  assert.equal(show('src/a.ts', "const total = sum(cart, 1.5) // it's"), "[word const] total = [call sum](cart, [number 1.5]) [note // it's]")
  assert.equal(show('a.rs', 'let name = "a // b"; Vec::new()'), '[word let] name = [text "a // b"]; [type Vec]::[word new]()')
  assert.equal(show('a.py', 'def f(x): # why'), '[word def] [call f](x): [note # why]')
  assert.equal(show('q.sql', 'SELECT * FROM t -- all'), '[word SELECT] * [word FROM] t [note -- all]')
  assert.equal(show('a.ts', ' * more of a comment'), '[note  * more of a comment]')
  assert.equal(show('a.ts', 'cart.type = "open'), 'cart.type = [text "open]')
  assert.equal(show('Dockerfile', 'FROM node'), '[word FROM] node')
  assert.equal(show('notes.txt', 'const a = 1'), 'const a = 1')
})

test('what changed can begin and end in a word, and nothing gets lost', () => {
  assert.equal(show('a.ts', 'return total', [4, 9]), '[word retu][word* rn][* to]tal'.replace('[* to]', '[*  to]'))
  assert.equal(show('a.md', 'abc', [0, 3]), '[* abc]')
  for (const line of ["it's 'x' `a${b}` \\ ' \"", '\t\u0e01\u0e34\u0e19 = "ร้าน"', '']) assert.equal(pieces(line, reads('a.ts'), [1, 3]).map((p) => p.text).join(''), line)
  const long = 'x = 1;'.repeat(2000)
  assert.equal(pieces(long, reads('a.js')).length, 1)
})
