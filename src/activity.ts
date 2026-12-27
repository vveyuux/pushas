import type { Account, Commits, Past, Repo } from './api'

/** Local date to your commits that day, by account id, 'wrong' (made as another account) or 'none'. */
export type Activity = Record<string, Record<string, number>>

/** Which account one of your commits counts for. */
export const keyOf = (email: string, account?: Account) =>
  !account ? 'none' : account.email.toLowerCase() === email ? account.id : 'wrong'

/** The color of a key: an account id, 'wrong', 'none', or a teammate. */
export const tone = (key: string, accounts: Account[]) =>
  key === 'wrong' ? 'var(--alert)' : (accounts.find((a) => a.id === key)?.color ?? 'var(--ring)')

export type Tally = { repos: number; commits: number; fix: number; pushed: number; wrong: Record<string, { fix: number; pushed: number }> }

/** Every commit you ever made in a repo with an account. `wrong` has the repos where some were made as another account. */
export function tally(past: Past, repos: Repo[], accounts: Account[], own: Set<string>) {
  const all: Tally = { repos: 0, commits: 0, fix: 0, pushed: 0, wrong: {} }
  for (const repo of repos) {
    const account = accounts.find((a) => a.id === repo.account)
    if (!account) continue
    all.repos++
    for (const [email, [count, fix]] of Object.entries(past[repo.path] ?? {})) {
      if (!own.has(email)) continue
      all.commits += count
      if (keyOf(email, account) !== 'wrong') continue
      const here = (all.wrong[repo.path] ??= { fix: 0, pushed: 0 })
      for (const sum of [all, here]) {
        sum.fix += fix
        sum.pushed += count - fix
      }
    }
  }
  return all
}

/** Emails with your name that you haven't said anything about, the one with the most commits first. */
export function strangers(past: Past, own: Set<string>, others: Record<string, boolean>) {
  const counts: Record<string, number> = {}
  for (const emails of Object.values(past)) {
    for (const [email, [count]] of Object.entries(emails)) if (!own.has(email) && !(email in others)) counts[email] = (counts[email] ?? 0) + count
  }
  return Object.entries(counts).map(([email, count]) => ({ email, count })).sort((a, b) => b.count - a.count)
}

/** Sorts commits by account here and not in git, so a new account shows at once. */
export function sortCommits(commits: Commits, repos: Repo[], accounts: Account[]) {
  const days: Activity = {}
  for (const repo of repos) {
    const account = accounts.find((a) => a.id === repo.account)
    for (const [day, emails] of Object.entries(commits[repo.path] ?? {})) {
      const counts = (days[day] ??= {})
      for (const [email, count] of Object.entries(emails)) {
        const key = keyOf(email, account)
        counts[key] = (counts[key] ?? 0) + count
      }
    }
  }
  return days
}
