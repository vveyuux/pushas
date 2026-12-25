import { invoke } from '@tauri-apps/api/core'

export type Account = {
  id: string
  label: string
  color: string
  name: string
  email: string
  host: string
  key: string
  username?: string | null
  public_key?: string | null
  /** The username and email the user said belong together. */
  confirmed?: string | null
  /** Connected, but nobody confirmed that the email is on the same host account. */
  unsure?: boolean
  /** Another account here that is the same user on the same host. */
  twin?: string | null
}

export type Repo = {
  path: string
  name: string
  remote: string | null
  account: string | null
  problem: string | null
  /** What git puts on commits here right now. */
  email: string
  /** Paths of submodules that aren't in the list. */
  inside: string[]
}

export type Snapshot = {
  accounts: Account[]
  repos: Repo[]
  keys: string[]
  default_name: string
  default_email: string
  /** The settings folder. */
  dir: string
}

/** Bytes on disk. `git` and `rebuildable` are parts of `total`. */
export type Size = { total: number; git: number; rebuildable: number }

export type Folder = { path: string; name: string; repos: { path: string; name: string }[] }

/** Repo path to local date to how many commits you made that day, by email. */
export type Commits = Record<string, Record<string, Record<string, number>>>

/** `day` and `time` are local, `refs` are the full names of its branches and tags. */
export type Commit = {
  id: string
  parents: string[]
  day: string
  time: string
  name: string
  email: string
  refs: string
  subject: string
}

/** The rest of a commit, to search in. */
export type Text = { body: string; files: string[] }

/** `added` and `removed` count lines, null for files that aren't text. */
export type Change = { path: string; added: number | null; removed: number | null }

export const api = {
  load: () => invoke<Snapshot>('load'),
  commits: (days: number) => invoke<Commits>('commits', { days }),
  commitsOn: (day: string) => invoke<Record<string, Commit[]>>('commits_on', { day }),
  graph: (path: string) => invoke<Commit[]>('graph', { path }),
  texts: (path: string) => invoke<Record<string, Text>>('texts', { path }),
  detail: (path: string, id: string) => invoke<{ body: string; files: Change[] }>('detail', { path, id }),
  saveAccount: (account: Account) => invoke<string>('save_account', { account }),
  deleteAccount: (id: string) => invoke<void>('delete_account', { id }),
  checkAccount: (id: string) => invoke<string>('check_account', { id }),
  confirmEmail: (id: string) => invoke<void>('confirm_email', { id }),
  scan: (path: string) => invoke<Folder[]>('scan', { path }),
  addRepos: (paths: string[]) => invoke<void>('add_repos', { paths }),
  measure: (path: string) => invoke<Size>('measure', { path }),
  setIcon: (png: number[]) => invoke<void>('set_icon', { png }),
  removeRepo: (path: string) => invoke<void>('remove_repo', { path }),
  assign: (paths: string[], account: string | null) => invoke<void>('assign', { paths, account }),
}
