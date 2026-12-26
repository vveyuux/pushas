import assert from 'node:assert/strict'
import test from 'node:test'
import { place } from './hosts.ts'

test('a remote splits into its host, owner and name', () => {
  assert.deepEqual(place('github.com/acme/shop'), { host: 'github.com', owner: 'acme', name: 'shop' })
  assert.deepEqual(place('gitlab.com/acme/web/shop'), { host: 'gitlab.com', owner: 'gitlab.com/acme/web', name: 'shop' })
  for (const path of ['/srv/git/shop', '../shared/shop', 'C:\\git\\shop', 'file:///srv/git/shop'])
    assert.deepEqual(place(path), { host: '', owner: path, name: '' })
  assert.deepEqual(place(null), { host: '', owner: '', name: '' })
})
