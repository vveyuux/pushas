import type { Draft, Step } from './api'

type Words = { subject: string; body: string }
/** A commit with what you wrote for it. */
export type Slip = Draft & { message?: Words }

/** What one commit will be: an old one, and those that went into it, new to old. */
export type Pile = { head: Draft; joined: Slip[]; message?: Words; dropped?: boolean }

export const piles = (drafts: Draft[]): Pile[] => drafts.map((head) => ({ head, joined: [] }))

/** The pile at `at` goes into the older one below it. */
export function join(all: Pile[], at: number): Pile[] {
  const [top, under] = [all[at], all[at + 1]]
  if (!top || !under) return all
  return all.toSpliced(at, 2, { ...under, joined: [...top.joined, top.message ? { ...top.head, message: top.message } : top.head, ...under.joined] })
}

/** Takes one out again, to right above the pile it was in. */
export function part(all: Pile[], at: number, id: string): Pile[] {
  const pile = all[at]
  const slip = pile.joined.find((d) => d.id === id)
  if (!slip) return all
  const { message, ...head } = slip
  return all.toSpliced(at, 1, { head, joined: [], ...(message && { message }) }, { ...pile, joined: pile.joined.filter((d) => d !== slip) })
}

export function move(all: Pile[], from: number, to: number): Pile[] {
  const pile = all[from]
  return !pile || to < 0 || to >= all.length || from === to ? all : all.toSpliced(from, 1).toSpliced(to, 0, pile)
}

export const words = (pile: Pile) => pile.message ?? { subject: pile.head.subject, body: pile.head.body }

/** The cards as you left them, for the commits there are now: those of then, maybe with new ones on top. Nothing when it can't go on like that. */
export function resume(all: Pile[], was: Draft[], next: Draft[]): Pile[] | undefined {
  const above = next.findIndex((d) => d.id === was[0]?.id)
  if (above < 0 || next.length !== above + was.length || !was.every((d, i) => next[above + i].id === d.id && next[above + i].pushed === d.pushed)) return
  return [...piles(next.slice(0, above)), ...all]
}

/** From old to new, as git wants to hear it. */
export const steps = (all: Pile[]): Step[] =>
  all.toReversed().flatMap(({ head, joined, message, dropped }) => {
    if (dropped) return [head, ...joined.toReversed()].map(({ id }): Step => ({ id, how: 'drop' }))
    const said = message && [message.subject.trim(), message.body.trim()].filter(Boolean).join('\n\n')
    const same = !message || (message.subject.trim() === head.subject && message.body.trim() === head.body)
    return [{ id: head.id, how: 'keep', ...(same ? {} : { message: said }) } satisfies Step, ...joined.toReversed().map(({ id }): Step => ({ id, how: 'join' }))]
  })

/** Whether anything would be different. */
export const changed = (all: Pile[], drafts: Draft[]) => {
  const was = drafts.toReversed()
  return steps(all).some((step, i) => step.how !== 'keep' || step.message !== undefined || step.id !== was[i]?.id)
}
