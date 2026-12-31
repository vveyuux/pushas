import { invoke } from '@tauri-apps/api/core'
import type { Person } from './message'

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
  /** Git signs every commit with its key. */
  sign?: boolean
  /** The fingerprint of the GPG key it signs with, null for the key it pushes with. */
  gpg?: string | null
}

/** A GPG key of yours that can sign. `id` is its fingerprint, `who` everyone it says it belongs to. */
export type Gpg = { id: string; who: string[] }

export const linked = (account: Account) => !!(account.username || account.open)
/** One key can belong to two accounts, on two hosts. */
export const shares = (a: Account, b: Account) => a.key === b.key || (!!a.gpg && a.gpg === b.gpg)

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
  /** The account whose key git signs them with, null when it doesn't or with a key that isn't here. */
  signer: string | null
  /** Paths of submodules that aren't in the list. */
  inside: string[]
  /** Your own, to find it by. Git knows nothing of them. */
  tags: string[]
}

/** Something that isn't where it was. `drive` isn't connected, `git` is a folder without its .git. `account` is whose key or folder it is. */
export type Gone = { kind: 'repo' | 'folder' | 'key'; path: string; why: 'drive' | 'git' | 'moved'; account: string | null }

/** Something PushAs found again, or a settings file it put back. */
export type Moved = { kind: Gone['kind'] | 'settings'; name: string; to: string }

/** What only this computer has of a repo. Without `remote` it was never pushed, and `linked` has its git in another repo. */
export type Losing = { commits: number; changes: number; stashes: number; remote: boolean; unknown: boolean; linked: boolean; inside: string[]; modules: string[] }

export type Snapshot = {
  /** There is no git yet, so nothing was read from the repos. */
  gitless?: boolean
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
  /** The color of each tag, by its name. */
  tag_colors: Record<string, string>
  keys: string[]
  default_name: string
  default_email: string
  /** The settings folder. */
  dir: string
}

/** Bytes on disk. `git` and `rebuildable` are parts of `total`. */
export type Size = { total: number; git: number; rebuildable: number }

/** A folder to choose from. `git` is a repo itself, `repos` aren't in the list yet and `listed` counts those that are. */
export type Entry = { path: string; name: string; git: boolean; repos: { path: string; name: string; host: string | null }[]; listed: number; start: boolean }

/** What is in a folder, or the folders that were dropped, without a path then. `inside` is the repo around it, `start` says git can begin here. */
export type Place = { path: string; name: string; inside: string | null; start: boolean; project: boolean; entries: Entry[] }

/** How a folder and a repo with files came together, see `Joined` in Rust. */
export type Joined = { how: 'files' | 'same' | 'newer' | 'merged' | 'apart' | 'mixed'; came: number; both: string[]; ahead: number; left: string[] }

/** How much a clone gets: `lean` leaves out what the files were before, and `new` has only the newest commits. */
export type Much = 'all' | 'lean' | 'new'

/** How far a clone is, in percent. */
export type Progress = { share: number; size: string; unpacking: boolean }

/** What the app says: an error, or something it needs to know, or just that it is done. */
export type Tone = '' | 'bad' | 'ask'
/** Something to press next to an error. */
export type Act = { label: string; run: () => void; /** The other way. */ or?: Act }

/** A folder without git: what a first commit would have, names of some of it, and names of what stays out. */
export type Fresh = { files: number; bytes: number; names: string[]; left: string[]; account: string | null }

/** Paths, only the first ones, and how many there are. A folder ends in a slash. */
type Few = { list: string[]; count: number }
/** What lines would do as .gitignore. `loose` isn't in git and not kept out, `known` is in git although the lines say no. */
export type Tried = { out: Few; loose: Few; known: string[] }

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

/** What a signature on a commit says. It is `bad` when it belongs to something else, `unknown` when only another program can tell. `account` is whose key it is, null for one that isn't here. */
export type Signed = { state: 'good' | 'bad' | 'unknown'; account: string | null }

/** Commits with a wrong email that aren't pushed. `signed` is how many lose their signature when they are fixed. */
export type Fixable = { ids: string[]; signed: number; submodule: boolean }

/** A file that isn't as it was in the last commit. `kind` is the letter git has for it, ? for a new one, two letters for a clash. `repo` is a repo of its own. */
export type Item = { path: string; from: string | null; kind: string; repo: boolean }

/** What git waits for the end of. `abort` says all of it can be taken back, `at` and `of` count the commits of a rebase. */
export type Halfway = { what: 'merge' | 'squash' | 'rebase' | 'tidy' | 'cherry-pick' | 'revert' | 'stash' | 'patch' | 'bisect'; ours: string; theirs: string; at: number; of: number; abort: boolean; hunt: Hunt | null }
/** How far you are in finding the commit that broke something. `said` has a letter for each answer: g, b or s. With none `left` and nothing `found` the rest was skipped. */
export type Hunt = { said: string; among: number; left: number; found: { id: string; subject: string; name: string; email: string } | null }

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
  /** Which files go into Git LFS, as patterns. */
  lfs: string[]
  /** It keeps files in Git LFS, which isn't on this computer. */
  no_lfs: boolean
}

/** Which change of a file: one that isn't in a commit yet, or that of a commit. */
export type Of = { file: string; from?: string | null; staged?: boolean; new?: boolean; commit?: string; /** Then it is all that changed from this commit to that one. */ base?: string; /** What only changed in spaces is left out. */ blind?: boolean }

/** Some lines that changed. Each starts with a space, + or -. */
export type Hunk = { id: string; old: number; new: number; title: string; text: string }

/** `parts` says that its hunks can be staged one by one. */
/** A file somebody keeps for themselves on the host. */
export type Lock = { id: string; path: string; who: string; mine: boolean }

/** `lfs` has the size before and after of a file in Git LFS. */
export type Diff = { kind: 'text' | 'binary' | 'image' | 'big' | 'repo' | 'lfs'; hunks: Hunk[]; mode: string | null; parts: boolean; lfs?: [number | null, number | null] | null }

/** The commit some lines are from. Without an `id` they aren't in one yet. `before` is the commit that had the file before it, and its name there. */
export type Source = { id: string; name: string; email: string; at: number; subject: string; before: [commit: string, file: string] | null }
/** Who wrote each line of a file. `from` is where the lines begin in their commit. */
export type Blame = { kind: 'text' | 'binary' | 'big'; text: string; sources: Source[]; stretches: { source: number; lines: number; from: number }[] }

/** Every file of a commit. One with a / at the end is a repo of its own. */
export type Files = { id: string; files: string[] }
/** A file as it was in a commit. Only a `text` has one. */
export type Content = { kind: 'text' | 'image' | 'lfs' | 'binary' | 'big'; text: string; size: number }

/** All that is different between two commits. `ahead` are commits only the second one has, `behind` those only the first has. */
export type Compared = { from: string; to: string; files: Change[]; ahead: number; behind: number }
/** A commit that brought a piece of code or took it away, in so many lines. */
export type Trace = { id: string; file: string; added: number; removed: number }

export type Side = 'ours' | 'theirs'
export type Part = { same: string } | { ours: string; base: string | null; theirs: string }
/** A file both sides changed. `ours` and `theirs` say who still has it. */
export type Clash = { kind: 'text' | 'binary' | 'big' | 'unclear'; parts: Part[]; seen: string; ours: boolean; theirs: boolean }

/** `gone` is a branch whose upstream was removed on the host, `elsewhere` one that another folder is on. */
export type Branch = { name: string; id: string; upstream: string; ahead: number; behind: number; gone: boolean; at: number; subject: string; elsewhere: boolean }
export type Point = { name: string; id: string; at: number }
/** `new` is a commit with the files git didn't know. */
export type Stash = { id: string; message: string; at: number; new: string | null }
/** Another folder of the same repo. `main` is the one it began in, `here` the one you look at. */
export type Tree = { path: string; branch: string; id: string; main: boolean; here: boolean; locked: boolean; gone: boolean }
/** A repo inside this one. It is `missing` when its files never came, and `other` when it is on another commit than this repo wants. */
export type Module = { path: string; id: string; state: 'same' | 'other' | 'missing' | 'clash' }
/** `rebases` says what a pull does when both sides have new commits. */
export type Refs = { branches: Branch[]; remotes: { name: string; url: string; branches: Point[] }[]; tags: Point[]; stashes: Stash[]; trees: Tree[]; modules: Module[]; rebases: boolean; /** Older commits never came. */ short: boolean; /** The folders that are on this computer, null for all of them. */ only: string[] | null }
/** A commit the folder was on, and what brought it there. `lost` when no branch or tag has it. */
export type Been = { id: string; at: number; how: string; said: string; subject: string; lost: boolean }
/** A branch that can go. `alone` counts commits that are only in branches, and an `open` one is in use. */
export type Finished = { name: string; id: string; at: number; subject: string; why: 'merged' | 'squashed' | 'gone' | 'same'; alone: number; open: boolean }

/** One of the last commits, which can still change. `root` is the very first one. */
export type Draft = { id: string; subject: string; body: string; name: string; email: string; at: number; pushed: boolean; root: boolean; /** It changed a file that has changes now too. */ near: boolean }
/** What becomes of a commit. With `join` it goes into the one before it. */
export type Step = { id: string; how: 'keep' | 'join' | 'drop'; message?: string }

/** What a force push would do. `leaving` are the commits on the host that go, `again` says that a version of it is here. */
export type Forced = { branch: string; there: string; main: boolean; leaving: { id: string; subject: string; name: string; email: string; again: boolean }[]; coming: number }

/** An account from a file. `twin` is the one here with the same email on the same host, and `taken` who has a folder already. */
export type Offer = Pick<Account, 'label' | 'color' | 'name' | 'email' | 'host'> & { twin: string | null; dirs: { path: string; there: boolean; taken: string | null }[] }

/** Where the command `pushas` is. `fixed` came with the app, and `line` is what your shell needs to find it. */
export type Shim = { file: string | null; fixed: boolean; line: string | null }

/** What git doesn't have to look at: a file, a folder, or every file that ends in a dot and this. */
export type Out = { file: string } | { folder: string } | { kind: string }

/** What a merge would bring. `own` are commits only you have, and `always` says that your git makes a merge commit every time. */
export type Coming = { own: number; count: number; always: boolean; commits: { subject: string; body: string; name: string; email: string }[] }
/** `plain` only moves ahead when it can, `commit` always makes one, and with `squash` all of it is one new commit. */
export type JoinHow = 'plain' | 'commit' | 'squash'

/** What the commits changed stays staged, stays in the files, or goes. */
export type ResetHow = 'soft' | 'mixed' | 'hard'

/** Everything there is to do in a repo without a host, see `Act` in Rust. */
export type Deed =
  | { act: 'stage' | 'unstage' | 'discard' | 'resolve'; files: string[] }
  | { act: 'hunks'; file: string; ids: string[]; how: 'stage' | 'unstage' | 'discard' }
  | { act: 'commit'; message: string; amend: boolean }
  | { act: 'stash'; message: string; files?: string[] }
  | { act: 'lines'; file: string; picks: Record<string, number[]>; how: 'stage' | 'unstage' | 'discard' }
  | { act: 'unstash'; id: string; pop: boolean }
  | { act: 'drop-stash' | 'detach' | 'revert' | 'return' | 'into'; id: string }
  | { act: 'back'; id: string; kept: string | null }
  | { act: 'patch'; id: string; back?: boolean }
  | { act: 'receive'; file: string }
  | { act: 'bisect'; good: string; bad: string }
  | { act: 'verdict'; how: 'good' | 'bad' | 'skip' }
  | { act: 'pick'; ids: string[] }
  | { act: 'restore'; file: string; id: string; before: boolean }
  | { act: 'put'; file: string; blob: string | null }
  | { act: 'keep-stash'; id: string; message: string }
  | { act: 'merge'; name: string; how: JoinHow; message: string }
  | { act: 'switch' | 'rebase' | 'drop-ref' | 'drop-remote'; name: string }
  | { act: 'branch'; name: string; at: string; switch: boolean }
  | { act: 'rename'; name: string; to: string }
  | { act: 'keep-ref'; name: string; id: string; upstream: string }
  | { act: 'follow'; name: string; upstream: string }
  | { act: 'drop-branches'; names: string[] }
  | { act: 'keep-branches'; all: { name: string; id: string; upstream: string }[] }
  | { act: 'pulls'; rebase: boolean }
  | { act: 'tree'; path: string; branch: string; at?: string }
  | { act: 'drop-tree'; path: string }
  | { act: 'only'; folders: string[] | null }
  | { act: 'reset'; id: string; how: ResetHow }
  | { act: 'tag'; name: string; at: string; message: string }
  | { act: 'remote'; name: string; to: string; url: string }
  | { act: 'take'; file: string; side: Side }
  | { act: 'settle'; file: string; picks: string[]; seen: string }
  | { act: 'continue' | 'abort' }
  | { act: 'rewrite'; steps: Step[] }
  | { act: 'rewind'; from: string; to: string; staged: boolean }
  | { act: 'anyway' | 'unchecked'; deed: Deed }
  | { act: 'ignore'; what: Out[]; untrack: boolean }
  | { act: 'rules'; text: string | null; /** What the file was when it was read. */ seen: string | null; /** Files that go out of git, and those that come back. */ out: string[]; back: string[] }
  | { act: 'heed'; lines: string[]; files: string[] }
  | { act: 'big'; file: string; kind: boolean }
  | { act: 'small'; lines: string[]; files: string[]; staged: boolean }

/** `undo` takes it back. With `clash` it stopped halfway, because both sides changed the same lines. */
export type Did = { undo: Deed | null; clash: boolean; /** The commit you were on when no branch has it, and how many are like that. */ left: [id: string, count: number] | null }

/** A row in the menu bar of a Mac. Without a text it is a line. */
export type BarItem = { id: string; text?: string; note?: string; color?: number[]; chosen?: boolean; items?: BarItem[] }

/** The record on the player and its five buttons, for the menu bar. An icon is the name of an SF Symbol. */
export type BarSong = { name: string; color: number[]; on: boolean; volume: number; loudness: string; disc: [string, string]; keys: { id: string; label: string; icon: string; chosen: boolean }[] }

export const api = {
  load: () => invoke<Snapshot>('load'),
  /** Opens Apple's window that installs git. Fails on other computers. */
  getGit: () => invoke<void>('get_git'),
  /** Changes when something is committed, pushed or set in a repo. Cheap enough to ask every second. */
  stamp: () => invoke<string>('stamp'),
  commits: (days: number) => invoke<Commits>('commits', { days }),
  /** When you last committed in each, in seconds. */
  latest: () => invoke<Record<string, number>>('latest'),
  past: () => invoke<Past>('past'),
  setEmails: (emails: Record<string, boolean>) => invoke<void>('set_emails', { emails }),
  commitsOn: (day: string) => invoke<Record<string, Commit[]>>('commits_on', { day }),
  /** Up to 3000 commits after the first `skip`, and what else they say. */
  graph: (path: string, skip: number) => invoke<Commit[]>('graph', { path, skip }),
  texts: (path: string, skip: number) => invoke<Record<string, Text>>('texts', { path, skip }),
  detail: (path: string, id: string) => invoke<{ body: string; files: Change[] }>('detail', { path, id }),
  /** Whose signature is on a commit, null when it has none. */
  signed: (path: string, id: string) => invoke<Signed | null>('signed', { path, id }),
  /** Signs a commit nobody sees first, so it fails when the key can't sign. */
  setSign: (id: string, on: boolean, gpg?: string) => invoke<void>('set_sign', { id, on, gpg: gpg || null }),
  /** Asks the host, so it takes a while. */
  locks: (path: string) => invoke<Lock[]>('locks', { path }),
  lockFile: (path: string, file: string) => invoke<void>('lock_file', { path, file }),
  /** With `force` also the one of somebody else. */
  unlockFile: (path: string, { id, path: file }: Lock, force: boolean) => invoke<void>('unlock_file', { path, id, file, force }),
  gpgKeys: () => invoke<Gpg[]>('gpg_keys'),
  /** The half of a GPG key a host wants to have. */
  gpgPublic: (id: string) => invoke<string>('gpg_public', { id }),
  saveAccount: (account: Account) => invoke<string>('save_account', { account }),
  /** All of them, in the order they are shown. */
  sortAccounts: (ids: string[]) => invoke<void>('sort_accounts', { ids }),
  /** The tags of these repos from now on, by path, and the colors of these tags, by name. */
  setTags: (tags: Record<string, string[]>, colors: Record<string, string>) => invoke<void>('set_tags', { tags, colors }),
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
  clone: (link: string, account: string, to: string, much: Much) => invoke<boolean>('clone_repo', { link, account, to, much }),
  stopClone: () => invoke<void>('stop_clone'),
  /** `to` is the name of the branch there, asked for with `aim` when it follows one with another name. */
  push: (path: string, to?: string) => invoke<void>('push', { path, to }),
  /** What a force push of the branch you are on would take off the host. */
  forced: (path: string) => invoke<Forced>('forced', { path }),
  /** Pushes over what is there, as long as its last commit is still `there`. With `back` it puts that one there again. */
  replace: (path: string, there: string, back?: string) => invoke<void>('replace', { path, there, back }),
  /** The last commits of the branch you are on, new to old, until a merge. */
  drafts: (path: string) => invoke<Draft[]>('drafts', { path }),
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
  /** The file as it is now, or as it was in a commit. */
  blame: (path: string, file: string, commit?: string) => invoke<Blame>('blame', { path, file, commit }),
  /** All that was there at a commit, branch or tag. */
  files: (path: string, name: string) => invoke<Files>('files', { path, name }),
  content: (path: string, id: string, file: string) => invoke<Content>('content', { path, id, file }),
  /** Two commits or branches. With `since` it is only what the second one did after they parted. */
  compare: (path: string, from: string, to: string, since: boolean) => invoke<Compared>('compare', { path, from, to, since }),
  /** The commits that changed a file and its name there, also before it was renamed. */
  trail: (path: string, file: string, commit?: string) => invoke<[id: string, name: string][]>('trail', { path, file, commit }),
  /** The commits after which a text is in the code more or less often. A new search stops the one before, also without a text. */
  code: (path: string, text: string) => invoke<Trace[]>('code', { path, text }),
  /** The bytes of a picture before a change, or after it. */
  picture: (path: string, of: Of, after: boolean) => invoke<ArrayBuffer>('picture', { path, of, after }),
  clash: (path: string, file: string) => invoke<Clash>('clash', { path, file }),
  /** What a merge of this branch would bring, by its full name. */
  coming: (path: string, name: string) => invoke<Coming>('coming', { path, name }),
  /** How many commits a reset to this one takes off the branch you are on, and how many of those are on a host. */
  after: (path: string, id: string) => invoke<[count: number, pushed: number]>('after', { path, id }),
  /** How many commits only this branch has. */
  alone: (path: string, name: string) => invoke<number>('alone', { path, name }),
  /** Branches that are merged, or gone on the host. */
  finished: (path: string) => invoke<Finished[]>('finished', { path }),
  /** The last commits the folder was on. */
  places: (path: string) => invoke<Been[]>('places', { path }),
  /** Who wrote the last commits, alone or with somebody, new to old. */
  people: (path: string) => invoke<Person[]>('people', { path }),
  /** What every message begins with, from `commit.template`, and what it tells you about that. */
  template: (path: string) => invoke<{ text: string; hint: string }>('template', { path }),
  /** Writes commits to a file, from old to new, or without any what changed in these files. No files means all of them. */
  savePatch: (path: string, ids: string[], files: string[], to: string) => invoke<void>('save_patch', { path, ids, files, to }),
  /** What git would call a patch of this commit. */
  patchName: (path: string, id: string) => invoke<string>('patch_name', { path, id }),
  /** Opens the folder of a repo in the terminal you use. */
  terminal: (path: string) => invoke<void>('terminal', { path }),
  /** Gets the submodules at the commits a repo wants, or only one of them. */
  modules: (path: string, only?: string) => invoke<void>('modules', { path, only }),
  /** Opens a file where you write code, or the whole repo without one. */
  edit: (path: string, file = '') => invoke<void>('edit', { path, file }),
  /** The editors on this computer with their icons, which only a Mac hands out, and the one you chose. */
  editors: () => invoke<{ list: { name: string; app: string; icon: string | null }[]; now: string | null }>('editors'),
  /** What a double click on the top of a Mac window does. */
  zoom: () => invoke<void>('zoom'),
  setEditor: (app: string) => invoke<void>('set_editor', { app }),
  act: (path: string, act: Deed) => invoke<Did>('act', { path, act }),
  /** The .gitignore, null when there is none, and what a new project begins with. */
  rules: (path: string) => invoke<{ text: string | null; usual: string }>('rules', { path }),
  tryRules: (path: string, text: string) => invoke<Tried>('try_rules', { path, text }),
  /** Gets the older commits of a clone that has only the newest. */
  unshallow: (path: string) => invoke<void>('unshallow', { path }),
  /** Which accounts can read the repo behind a link, or with `write` push to it. */
  able: (link: string, write: boolean) => invoke<string[]>('able', { link, write }),
  useSsh: (path: string) => invoke<void>('use_ssh', { path }),
  clearOwn: (path: string) => invoke<void>('clear_own', { path }),
  trust: (path: string) => invoke<void>('trust', { path }),
  /** Gives back which ones have the account again they had before, with its ID. */
  addRepos: (paths: string[]) => invoke<[path: string, account: string][]>('add_repos', { paths }),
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
  /** Writes all accounts and their folders to a file, without their keys. */
  saveAccounts: (to: string) => invoke<void>('save_accounts', { to }),
  readAccounts: (file: string) => invoke<Offer[]>('read_accounts', { file }),
  /** Takes in the ones at these places in the file, each with a new key. Gives back how many are new. */
  takeAccounts: (file: string, chosen: number[]) => invoke<number>('take_accounts', { file, chosen }),
  /** The command `pushas` for the terminal. */
  shim: () => invoke<Shim>('shim'),
  setShim: (on: boolean) => invoke<Shim>('set_shim', { on }),
  /** The folder somebody asked for in a terminal, once. */
  visit: () => invoke<string | null>('visit'),
  /** The system and the git of this computer. */
  about: () => invoke<[system: string, git: string]>('about'),
  /** The new version, null when this is the latest. */
  findUpdate: () => invoke<string | null>('find_update'),
  /** Restarts the app when it is done. */
  installUpdate: () => invoke<void>('install_update'),
}
