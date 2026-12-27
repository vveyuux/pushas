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
  /** The account its folder gives it. `account` differs when the repo has its own. */
  folder: string | null
  problem: string | null
  /** What git puts on commits here right now. */
  email: string
  /** Paths of submodules that aren't in the list. */
  inside: string[]
}

export type Snapshot = {
  accounts: Account[]
  repos: Repo[]
  /** Folder path to the account id for every repo in it. */
  folders: Record<string, string>
  /** Git refuses commits in repos without an account. */
  guard: boolean
  /** Emails no account has, and if you said they are yours. */
  others: Record<string, boolean>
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

/** Repo path to email to how many commits you ever made, and how many of those can still be fixed. */
export type Past = Record<string, Record<string, [number, number]>>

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

/** Commits with a wrong email that aren't pushed. `signed` is how many lose their signature when they are fixed. */
export type Fixable = { ids: string[]; signed: number; submodule: boolean }

/** A row in the menu bar of a Mac. Without a text it is a line. */
export type BarItem = { id: string; text?: string; note?: string; color?: number[]; chosen?: boolean; items?: BarItem[] }

/** The record on the player and its five buttons, for the menu bar. An icon is the name of an SF Symbol. */
export type BarSong = { name: string; color: number[]; on: boolean; volume: number; loudness: string; disc: [string, string]; keys: { id: string; label: string; icon: string; chosen: boolean }[] }

export const api = {
  load: () => invoke<Snapshot>('load'),
  /** Changes when something is committed, pushed or set in a repo. Cheap enough to ask every second. */
  stamp: () => invoke<string>('stamp'),
  commits: (days: number) => invoke<Commits>('commits', { days }),
  past: () => invoke<Past>('past'),
  setEmails: (emails: Record<string, boolean>) => invoke<void>('set_emails', { emails }),
  commitsOn: (day: string) => invoke<Record<string, Commit[]>>('commits_on', { day }),
  /** Up to 3000 commits after the first `skip`, and what else they say. */
  graph: (path: string, skip: number) => invoke<Commit[]>('graph', { path, skip }),
  texts: (path: string, skip: number) => invoke<Record<string, Text>>('texts', { path, skip }),
  detail: (path: string, id: string) => invoke<{ body: string; files: Change[] }>('detail', { path, id }),
  saveAccount: (account: Account) => invoke<string>('save_account', { account }),
  deleteAccount: (id: string) => invoke<void>('delete_account', { id }),
  checkAccount: (id: string) => invoke<string>('check_account', { id }),
  confirmEmail: (id: string) => invoke<void>('confirm_email', { id }),
  scan: (path: string) => invoke<Folder[]>('scan', { path }),
  addRepos: (paths: string[]) => invoke<void>('add_repos', { paths }),
  measure: (path: string) => invoke<Size>('measure', { path }),
  setIcon: (png: number[]) => invoke<void>('set_icon', { png }),
  /** Without items it leaves the menu bar. */
  setBar: (items: BarItem[], alert: boolean, song: BarSong) => invoke<void>('set_bar', { items, alert, song }),
  removeRepo: (path: string) => invoke<void>('remove_repo', { path }),
  assign: (paths: string[], account: string | null) => invoke<void>('assign', { paths, account }),
  setFolder: (path: string, account: string | null) => invoke<void>('set_folder', { path, account }),
  setGuard: (on: boolean) => invoke<void>('set_guard', { on }),
  fixable: (path: string) => invoke<Fixable>('fixable', { path }),
  fix: (path: string) => invoke<number>('fix', { path }),
  /** The new version, null when this is the latest. */
  findUpdate: () => invoke<string | null>('find_update'),
  /** Restarts the app when it is done. */
  installUpdate: () => invoke<void>('install_update'),
}
