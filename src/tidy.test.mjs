import assert from 'node:assert/strict'
import test from 'node:test'
import { changed, join, move, part, piles, resume, steps } from './tidy.ts'

const drafts = ['c', 'b', 'a'].map((id) => ({ id, subject: `do ${id}`, body: '' }))
const plan = (all) => steps(all).map((s) => `${s.how[0]}${s.id}${s.message ? `:${s.message}` : ''}`).join(' ')

test('commits join, part, move and drop, and git hears it from old to new', () => {
  const all = piles(drafts)
  assert.equal(plan(all), 'ka kb kc')
  assert.equal(changed(all, drafts), false)
  const one = join(all, 0)
  assert.equal(plan(one), 'ka kb jc')
  const both = join(one, 0)
  assert.equal(plan(both), 'ka jb jc')
  assert.equal(plan(part(both, 0, 'b')), 'ka jc kb')
  assert.equal(plan(part(part(both, 0, 'c'), 1, 'b')), 'ka kb kc')
  assert.equal(plan(move(all, 0, 2)), 'kc ka kb')
  assert.equal(move(all, 0, 3), all)
  assert.equal(join(all, 2), all)
  assert.equal(plan(all.with(1, { ...all[1], dropped: true })), 'ka db kc')
})

test('a message only counts when it is another one', () => {
  const all = piles(drafts)
  const said = (subject, body = '') => all.with(1, { ...all[1], message: { subject, body } })
  assert.equal(changed(said(' do b '), drafts), false)
  assert.equal(plan(said('better', 'why\n')), 'ka kb:better\n\nwhy kc')
})

test('what you wrote for a commit goes along into another one and out again', () => {
  const all = piles(drafts).with(0, { head: drafts[0], joined: [], message: { subject: 'mine', body: '' } })
  const one = join(all, 0)
  assert.equal(one[0].joined[0].message.subject, 'mine')
  assert.deepEqual(part(one, 0, 'c'), all)
})

test('the cards go on for the same commits, with new ones on top', () => {
  const all = join(piles(drafts), 0)
  const more = [{ id: 'd', subject: 'do d', body: '' }, ...drafts]
  assert.equal(resume(all, drafts, structuredClone(drafts)).length, 2)
  assert.equal(plan(resume(all, drafts, more)), 'ka kb jc kd')
  assert.equal(resume(all, drafts, drafts.slice(1)), undefined)
  assert.equal(resume(all, drafts, drafts.with(1, { ...drafts[1], id: 'x' })), undefined)
  assert.equal(resume(all, drafts, drafts.with(2, { ...drafts[2], pushed: true })), undefined, 'one that is on the host now')
})
