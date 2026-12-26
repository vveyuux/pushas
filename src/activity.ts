import type { Account, Commits, Repo } from './api'

/** Local date to your commits that day, by account id, 'wrong' (made as another account) or 'none'. */
export type Activity = Record<string, Record<string, number>>

/** Which account one of your commits counts for. */
export const keyOf = (email: string, account?: Account) =>
  !account ? 'none' : account.email.toLowerCase() === email ? account.id : 'wrong'

/** The color of a key: an account id, 'wrong', 'none', or a teammate. */
export const tone = (key: string, accounts: Account[]) =>
  key === 'wrong' ? 'var(--alert)' : (accounts.find((a) => a.id === key)?.color ?? 'var(--ring)')

/** The repos with commits made as another account since a day. */
export const strays = (commits: Commits, repos: Repo[], accounts: Account[], since: string) =>
  repos.filter((repo) => {
    const account = accounts.find((a) => a.id === repo.account)
    return Object.entries(commits[repo.path] ?? {}).some(([day, emails]) => day >= since && Object.keys(emails).some((email) => keyOf(email, account) === 'wrong'))
  })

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
