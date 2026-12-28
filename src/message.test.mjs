import assert from 'node:assert/strict'
import { test } from 'node:test'
import { apart, message } from './message.ts'

const [bo, cy] = [{ name: 'Bo Chan', email: 'bo@acme.dev' }, { name: 'ซี มูน', email: 'cy@acme.dev' }]

test('who wrote it with you stands in the last lines', () => {
  assert.equal(message(' Fix it ', '\n', []), 'Fix it')
  assert.equal(message('Fix it', '', [bo, cy]), 'Fix it\n\nCo-authored-by: Bo Chan <bo@acme.dev>\nCo-authored-by: ซี มูน <cy@acme.dev>')
  assert.equal(message('Fix it', 'Because.\n', [bo]), 'Fix it\n\nBecause.\n\nCo-authored-by: Bo Chan <bo@acme.dev>')
  assert.equal(message('Fix it', 'Because.\n\nSigned-off-by: Ann <ann@acme.dev>', [bo]), 'Fix it\n\nBecause.\n\nSigned-off-by: Ann <ann@acme.dev>\nCo-authored-by: Bo Chan <bo@acme.dev>')
  assert.equal(message('Fix it', 'Co-Authored-By: Bo <BO@acme.dev>', [bo]), 'Fix it\n\nCo-Authored-By: Bo <BO@acme.dev>', 'only once')
})

test('and comes back out when you change that commit', () => {
  for (const [body, people] of [['', [bo]], ['Because.\n\nAnd so on.', [bo, cy]], ['Because.\n\nSigned-off-by: Ann <ann@acme.dev>', [cy]], ['Nobody', []]]) {
    assert.deepEqual(apart(message('Fix it', body, people).split('\n\n').slice(1).join('\n\n')), { body, people })
  }
})
