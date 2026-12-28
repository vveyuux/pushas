import assert from 'node:assert/strict'
import test from 'node:test'
import { glyphs, writes } from './glyphs.ts'
import { behind, createPage, hostName, keyPage, login, page, place, readLink, server, slug, web } from './hosts.ts'

test('a remote splits into its host, owner and name', () => {
  assert.deepEqual(place('github.com/acme/shop'), { host: 'github.com', owner: 'acme', name: 'shop' })
  assert.deepEqual(place('gitlab.com/acme/web/shop'), { host: 'gitlab.com', owner: 'gitlab.com/acme/web', name: 'shop' })
  for (const path of ['/srv/git/shop', '../shared/shop', 'C:\\git\\shop', 'file:///srv/git/shop'])
    assert.deepEqual(place(path), { host: '', owner: path, name: '' })
  assert.deepEqual(place(null), { host: '', owner: '', name: '' })
})

test('a folder name becomes a repo name and fills in the form on GitHub', () => {
  assert.equal(slug('My shop (new)'), 'My-shop-new')
  assert.equal(slug('.dotfiles'), 'dotfiles')
  assert.equal(slug('ร้านกาแฟ'), 'project')
  assert.equal(createPage('github.com', 'My shop', 'ann'), 'https://github.com/new?name=My-shop&visibility=private&owner=ann')
  assert.equal(createPage('github.com', 'shop', null), 'https://github.com/new?name=shop&visibility=private')
  assert.equal(createPage('git.acme.example', 'shop', 'ann'), 'https://git.acme.example')
})

test('whatever people paste to point at a repo is read', () => {
  const shop = { host: 'github.com', path: 'ann/shop' }
  for (const text of [
    'https://github.com/ann/shop',
    ' https://github.com/ann/shop.git ',
    'http://www.github.com/ann/shop/',
    'https://ann:token@github.com/ann/shop.git',
    'https://github.com/ann/shop/tree/main/src?tab=readme#top',
    'https://github.com/ann/shop/pull/12',
    'github.com/ann/shop',
    'git@github.com:ann/shop.git',
    'ssh://git@github.com:22/ann/shop.git',
    'ssh://git@ssh.github.com:443/ann/shop.git',
    'git clone git@github.com:ann/shop.git my-shop',
    'git clone --depth 1 "https://github.com/ann/shop.git"',
    'git clone -b feature/x https://github.com/ann/shop',
    'cd code/x && git clone git@github.com:ann/shop.git',
    'gh repo clone ann/shop',
    'ann/shop',
  ])
    assert.deepEqual(readLink(text, 'github.com'), shop, text)
  assert.deepEqual(readLink('ann/shop', 'gitlab.com'), { host: 'gitlab.com', path: 'ann/shop' })
  assert.deepEqual(readLink('https://gitlab.com/acme/web/shop/-/tree/main', 'github.com'), { host: 'gitlab.com', path: 'acme/web/shop' })
  assert.deepEqual(readLink('https://git.acme.example/ann/shop/src/branch/main/a', 'github.com'), { host: 'git.acme.example', path: 'ann/shop' })
  assert.deepEqual(readLink('git@git.sr.ht:~ann/shop', 'github.com'), { host: 'git.sr.ht', path: '~ann/shop' })
  for (const text of ['', 'shop', 'git clone', 'https://github.com/ann', 'github.com/', 'https://github.com', 'https://', '//', '/']) assert.equal(readLink(text, 'github.com'), null, text)
})

test('the dots can write every label an account can have, but not Thai', () => {
  for (const [sign, rows] of Object.entries(glyphs)) assert.ok(rows.length === 7 && rows.every((row) => row >= 0 && row < 32), sign)
  assert.ok(writes('Open source') && writes("Ann's R&D-team_2 (old)") && !writes('งาน'))
})

test('links of hosts that write them their own way', () => {
  const api = { host: 'dev.azure.com', path: 'acme/Shop/api' }
  for (const text of [
    'https://acme@dev.azure.com/acme/Shop/_git/api',
    'https://dev.azure.com/acme/Shop/_git/api?path=/src',
    'https://acme.visualstudio.com/Shop/_git/api',
    'https://acme.visualstudio.com/DefaultCollection/Shop/_git/api',
    'git clone git@ssh.dev.azure.com:v3/acme/Shop/api',
    'acme@vs-ssh.visualstudio.com:v3/acme/Shop/api',
  ])
    assert.deepEqual(readLink(text, 'github.com'), api, text)
  assert.deepEqual(readLink('https://dev.azure.com/acme/_git/shop', 'github.com'), { host: 'dev.azure.com', path: 'acme/shop/shop' })
  assert.equal(readLink('https://dev.azure.com/acme/Shop', 'github.com'), null)
  for (const [text, host, path] of [
    ['https://huggingface.co/ann/words/tree/main', 'huggingface.co', 'ann/words'],
    ['git@hf.co:datasets/ann/words', 'huggingface.co', 'datasets/ann/words'],
    ['https://code.launchpad.net/~ann/shop/+git/shop/+ref/main', 'git.launchpad.net', '~ann/shop/+git/shop'],
    ['ssh://APKAEXAMPLE@git-codecommit.eu-west-1.amazonaws.com/v1/repos/Shop', 'git-codecommit.eu-west-1.amazonaws.com', 'v1/repos/Shop'],
    ['https://sourceforge.net/p/shop/code/ci/master/tree/', 'git.code.sf.net', 'p/shop/code'],
    ['ssh://git@code.acme.example:7999/shop/api.git', 'code.acme.example', 'shop/api'],
  ])
    assert.deepEqual(readLink(text, 'github.com'), { host, path }, text)
})

test('the pages of a repo are where the host has them', () => {
  assert.equal(web('dev.azure.com/acme/Shop/api'), 'https://dev.azure.com/acme/Shop/_git/api')
  assert.equal(page('dev.azure.com/acme/Shop/api', 'request', 'fix/late'), 'https://dev.azure.com/acme/Shop/_git/api/pullrequestcreate?sourceRef=fix%2Flate')
  assert.equal(page('git-codecommit.eu-west-1.amazonaws.com/v1/repos/Shop', 'branch', 'fix/late'), 'https://eu-west-1.console.aws.amazon.com/codesuite/codecommit/repositories/Shop/browse/refs/heads/fix/late')
  assert.equal(page('code.acme.example/ann/shop', 'commit', 'abc', 'gitlab'), 'https://code.acme.example/ann/shop/-/commit/abc')
  assert.equal(page('code.acme.example/ann/shop', 'commit', 'abc'), 'https://code.acme.example/ann/shop/commit/abc')
  assert.equal(keyPage('code.acme.example', 'gitea'), 'https://code.acme.example/user/settings/keys')
  assert.equal(hostName('git-codecommit.eu-west-1.amazonaws.com'), 'AWS CodeCommit')
  for (const name of ['github.com', 'github.com-work', 'work.github.com', 'me-GitHub.com']) assert.equal(behind(name), 'github.com', name)
  for (const name of ['mygithub.com', 'github.com.example', 'git.acme.example', 'github-work']) assert.equal(behind(name), name)
  assert.deepEqual([login('git-codecommit.eu-west-1.amazonaws.com'), login('git.launchpad.net'), login('github.com')], ['key ID', 'name', undefined])
})

test('a server of your own can have a user and a port', () => {
  assert.deepEqual(server('Git.acme.example'), { user: '', host: 'git.acme.example', port: null })
  assert.deepEqual(server('git.acme.example:2222'), { user: '', host: 'git.acme.example', port: 2222 })
  assert.deepEqual(server('ssh://forgejo@git.acme.example:2222/ann/shop.git'), { user: 'forgejo', host: 'git.acme.example', port: 2222 })
  assert.deepEqual(server('git@git.acme.example:ann/shop.git'), { user: 'git', host: 'git.acme.example', port: null })
  assert.deepEqual(server(''), { user: '', host: '', port: null })
})
