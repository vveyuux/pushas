import assert from 'node:assert/strict'
import { test } from 'node:test'
import { scrub } from './scrub.ts'

const own = { repo: ['billing-api', 'ร้านกาแฟ', '/Users/ann/my code/billing-api'], account: ['Work', 'Ann Lee', 'ann-acme'], owner: ['acme'], host: ['git.acme.example'], x: [null, undefined, '', 'a'] }

test('nothing of yours is left in an error', () => {
  const said = [
    "[key] git failed: fatal: '/Users/ann/my code/billing-api' does not appear to be a git repository",
    'ERROR: Permission to acme/billing-api.git denied to ann-acme.',
    'git@github.com:acme/secret-shop.git: Repository not found.',
    'fatal: unable to access https://ann:token123@git.acme.example/x/secret-shop.git/: Could not resolve host',
    "error: pathspec 'feature/secret-plan' did not match",
    'These files would be overwritten: src/secret/plan.ts, secret-contract.docx, ร้าน.md',
    'Author identity unknown for ann@acme.dev <Ann.Lee@Home.example>',
    'No key at C:\\Users\\Ann\\.ssh\\pushas_secret and ~/.ssh/pushas_secret or /private/var/secret',
    'ANN LEE pushed 0123456789abcdef to ร้านกาแฟ on refs/heads/secret/plan',
  ]
  const text = scrub(said.join('\n'), own)
  assert.doesNotMatch(text, /ann|lee|secret|acme|billing|token|ร้าน|0123456|home/i, text)
  assert.equal(text.split('\n').length, said.length)
})

test('but what helps to find the problem is', () => {
  const same = ['[network] git failed: fatal: the remote end hung up unexpectedly', 'git version 2.39.5 is too old, github.com closed the connection on port 22', "error: unknown option '--fixed-value'", 'Workers of work-in-progress']
  for (const text of same.slice(0, 3)) assert.equal(scrub(text, own), text)
  assert.equal(scrub(same[3], own), 'Workers of <account>-in-progress', 'a whole word, not a part of one')
})
