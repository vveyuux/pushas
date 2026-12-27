import { invoke } from '@tauri-apps/api/core'

export type Account = {
  id: string
  label: string
  color: string
  name: string
  email: string
  host: string
  key: string
  /** The name ssh logs in with, when it isn't git. */
  user?: string
  port?: number | null
  username?: string | null
  /** The host took the key the last time. Not every host says whose it is. */
  open?: boolean
  /** The program the host runs, when it said so. */
  runs?: string | null
  public_key?: string | null
  /** The username and email the user said belong together. */
  confirmed?: string | null
  /** Connected, but nobody confirmed that the email is on the same host account. */
  unsure?: boolean
  /** Another account here that is the same user on the same host. */
  twin?: string | null
  /** Port 22 was closed the last time, so it goes through 443. */
  door?: boolean
}

export const linked = (account: Account) => !!(account.username || account.open)

export type Repo = {
  path: string
  name: string
  remote: string | null
  account: string | null
  /** The account its folder gives it. `account` differs when the repo has its own. */
  folder: string | null
  problem: string | null
  /** What can solve the problem. `own` are the lines in the way for that one. */
  remedy: 'ssh' | 'own' | 'host' | 'trust' | null
  own: string[]
  /** Commits of the branch you are on that aren't on the remote, and the other way around when git last asked. */
  ahead: number
  behind: number
  /** What git puts on commits here right now. */
  email: string
  /** Paths of submodules that aren't in the list. */
  inside: string[]
}

/** Something that isn't where it was. `drive` isn't connected, `git` is a folder without its .git. `account` is whose key or folder it is. */
export type Gone = { kind: 'repo' | 'folder' | 'key'; path: string; why: 'drive' | 'git' | 'moved'; account: string | null }

/** Something PushAs found again, or a settings file it put back. */
export type Moved = { kind: Gone['kind'] | 'settings'; name: string; to: string }

/** What only this computer has of a repo. Without `remote` it was never pushed, and `linked` has its git in another repo. */
export type Losing = { commits: number; changes: number; stashes: number; remote: boolean; unknown: boolean; linked: boolean; inside: string[]; modules: string[] }

export type Snapshot = {
  gone: Gone[]
  /** A settings file of PushAs is missing. */
  broken: boolean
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

/** A folder to choose from. `git` is a repo itself, `repos` aren't in the list yet and `listed` counts those that are. */
export type Entry = { path: string; name: string; git: boolean; repos: { path: string; name: string }[]; listed: number; start: boolean }

/** What is in a folder, or the folders that were dropped, without a path then. `inside` is the repo around it, `start` says git can begin here. */
export type Place = { path: string; name: string; inside: string | null; start: boolean; project: boolean; entries: Entry[] }

/** How a folder and a repo with files came together, see `Joined` in Rust. */
export type Joined = { how: 'files' | 'same' | 'newer' | 'merged' | 'apart' | 'mixed'; came: number; both: string[]; ahead: number; left: string[] }

/** How far a clone is, in percent. */
export type Progress = { share: number; size: string; unpacking: boolean }

/** Something to press next to an error. */
export type Act = { label: string; run: () => void }

/** A folder without git: what a first commit would have, names of some of it, and names of what stays out. */
export type Fresh = { files: number; bytes: number; names: string[]; left: string[]; account: string | null }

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
export type Change = { path: string; from: string | null; added: number | null; removed: number | null }

/** Commits with a wrong email that aren't pushed. `signed` is how many lose their signature when they are fixed. */
export type Fixable = { ids: string[]; signed: number; submodule: boolean }

/** A file that isn't as it was in the last commit. `kind` is the letter git has for it, ? for a new one, two letters for a clash. `repo` is a repo of its own. */
export type Item = { path: string; from: string | null; kind: string; repo: boolean }

/** What git waits for the end of. `abort` says all of it can be taken back, `at` and `of` count the commits of a rebase. */
export type Halfway = { what: 'merge' | 'rebase' | 'cherry-pick' | 'revert' | 'stash' | 'patch' | 'bisect'; ours: string; theirs: string; at: number; of: number; abort: boolean }

/** What is going on in a repo right now. Without a branch you are on a commit. */
export type Work = {
  branch: string
  head: string
  upstream: string
  staged: Item[]
  changed: Item[]
  clash: Item[]
  halfway: Halfway | null
  last: { subject: string; body: string; pushed: boolean } | null
}

/** Which change of a file: one that isn't in a commit yet, or that of a commit. */
export type Of = { file: string; from?: string | null; staged?: boolean; new?: boolean; commit?: string }

/** Some lines that changed. Each starts with a space, + or -. */
export type Hunk = { id: string; old: number; new: number; title: string; text: string }

/** `parts` says that its hunks can be staged one by one. */
export type Diff = { kind: 'text' | 'binary' | 'image' | 'big' | 'repo'; hunks: Hunk[]; mode: string | null; parts: boolean }

export type Side = 'ours' | 'theirs'
export type Part = { same: string } | { ours: string; base: string | null; theirs: string }
/** A file both sides changed. `ours` and `theirs` say who still has it. */
export type Clash = { kind: 'text' | 'binary' | 'big'; parts: Part[]; seen: string; ours: boolean; theirs: boolean }

/** `gone` is a branch whose upstream was removed on the host, `elsewhere` one that another folder is on. */
export type Branch = { name: string; id: string; upstream: string; ahead: number; behind: number; gone: boolean; at: number; subject: string; elsewhere: boolean }
export type Point = { name: string; id: string; at: number }
/** `new` is a commit with the files git didn't know. */
export type Stash = { id: string; message: string; at: number; new: string | null }
export type Refs = { branches: Branch[]; remotes: { name: string; url: string; branches: Point[] }[]; tags: Point[]; stashes: Stash[] }

/** Everything there is to do in a repo without a host, see `Act` in Rust. */
export type Deed =
  | { act: 'stage' | 'unstage' | 'discard' | 'resolve'; files: string[] }
  | { act: 'hunks'; file: string; ids: string[]; how: 'stage' | 'unstage' | 'discard' }
  | { act: 'commit'; message: string; amend: boolean }
  | { act: 'stash'; message: string }
  | { act: 'unstash'; id: string; pop: boolean }
  | { act: 'drop-stash' | 'detach' | 'pick' | 'revert' | 'back' | 'patch'; id: string }
  | { act: 'keep-stash'; id: string; message: string }
  | { act: 'switch' | 'merge' | 'rebase' | 'drop-ref' | 'drop-remote'; name: string }
  | { act: 'branch'; name: string; at: string; switch: boolean }
  | { act: 'rename'; name: string; to: string }
  | { act: 'keep-ref'; name: string; id: string; upstream: string }
  | { act: 'follow'; name: string; upstream: string }
  | { act: 'reset'; id: string; soft: boolean }
  | { act: 'tag'; name: string; at: string; message: string }
  | { act: 'remote'; name: string; to: string; url: string }
  | { act: 'take'; file: string; side: Side }
  | { act: 'settle'; file: string; picks: string[]; seen: string }
  | { act: 'continue' | 'abort' }

/** `undo` takes it back. With `clash` it stopped halfway, because both sides changed the same lines. */
export type Did = { undo: Deed | null; clash: boolean }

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
  browse: (paths: string[]) => invoke<Place>('browse', { paths }),
  look: (path: string) => invoke<Fresh>('look', { path }),
  /** Starts git in a folder, with a first commit if you want one. */
  begin: (path: string, account: string, commit: boolean) => invoke<void>('begin', { path, account, commit }),
  /** What the first commit of a repo would have, null when it has commits. */
  first: (path: string) => invoke<Fresh | null>('first', { path }),
  /** The first push, to the empty repo behind the link. With `commit` it makes the first commit before that. */
  publish: (path: string, link: string, commit: boolean) => invoke<void>('publish', { path, link, commit }),
  /** Connects a folder to a repo that has files, and starts git there first when it has none. Pushes nothing. */
  join: (path: string, account: string, link: string) => invoke<Joined>('join', { path, account, link }),
  /** Sends `clone` events with its `Progress`. False when some submodules didn't come. */
  clone: (link: string, account: string, to: string) => invoke<boolean>('clone_repo', { link, account, to }),
  stopClone: () => invoke<void>('stop_clone'),
  push: (path: string) => invoke<void>('push', { path }),
  /** How many commits came. With `stay` it stops where both sides changed the same lines, and that gives null. */
  pull: (path: string, stay = false) => invoke<number | null>('pull', { path, stay }),
  /** Asks the hosts what is new. Gives back what went wrong, by path. */
  fetch: (paths: string[]) => invoke<Record<string, string>>('fetch', { paths }),
  /** Pushes a tag, by its full name. */
  send: (path: string, remote: string, name: string) => invoke<void>('send', { path, remote, name }),
  /** Removes a branch or tag on the host, by its full name. */
  unsend: (path: string, remote: string, name: string) => invoke<void>('unsend', { path, remote, name }),
  work: (path: string) => invoke<Work>('work', { path }),
  refs: (path: string) => invoke<Refs>('refs', { path }),
  diff: (path: string, of: Of) => invoke<Diff>('diff', { path, of }),
  /** The bytes of a picture before a change, or after it. */
  picture: (path: string, of: Of, after: boolean) => invoke<ArrayBuffer>('picture', { path, of, after }),
  clash: (path: string, file: string) => invoke<Clash>('clash', { path, file }),
  /** How many commits only this branch has. */
  alone: (path: string, name: string) => invoke<number>('alone', { path, name }),
  /** Opens a file where you write code, or the whole repo without one. */
  edit: (path: string, file = '') => invoke<void>('edit', { path, file }),
  /** The editors on this computer with their icons, which only a Mac hands out, and the one you chose. */
  editors: () => invoke<{ list: { name: string; app: string; icon: string | null }[]; now: string | null }>('editors'),
  /** What a double click on the top of a Mac window does. */
  zoom: () => invoke<void>('zoom'),
  setEditor: (app: string) => invoke<void>('set_editor', { app }),
  act: (path: string, act: Deed) => invoke<Did>('act', { path, act }),
  unshallow: (path: string) => invoke<void>('unshallow', { path }),
  /** Which accounts can read the repo behind a link, or with `write` push to it. */
  able: (link: string, write: boolean) => invoke<string[]>('able', { link, write }),
  useSsh: (path: string) => invoke<void>('use_ssh', { path }),
  clearOwn: (path: string) => invoke<void>('clear_own', { path }),
  trust: (path: string) => invoke<void>('trust', { path }),
  addRepos: (paths: string[]) => invoke<void>('add_repos', { paths }),
  measure: (path: string) => invoke<Size>('measure', { path }),
  setIcon: (png: number[]) => invoke<void>('set_icon', { png }),
  /** Without items it leaves the menu bar. */
  setBar: (items: BarItem[], alert: boolean, song: BarSong) => invoke<void>('set_bar', { items, alert, song }),
  /** Looks for what is gone, and uses it where it is now. */
  follow: () => invoke<Moved[]>('follow'),
  relink: (from: string, to: string) => invoke<void>('relink', { from, to }),
  losing: (path: string) => invoke<Losing>('losing', { path }),
  /** To the trash: only the .git, or the whole folder. */
  discard: (path: string, all: boolean) => invoke<void>('discard', { path, all }),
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
