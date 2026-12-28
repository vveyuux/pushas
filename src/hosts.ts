type Host = {
  host: string
  name: string
  keys: string
  create: string
  /** What ssh logs in with there, when that isn't `git` for everyone. */
  user?: 'name' | 'key ID'
}

/** Public hosts, checked in December 2026. `hosts.rs` knows how each of them writes its links. */
export const hosts: Host[] = [
  { host: 'github.com', name: 'GitHub', keys: 'https://github.com/settings/ssh/new', create: 'https://github.com/new' },
  { host: 'gitlab.com', name: 'GitLab', keys: 'https://gitlab.com/-/user_settings/ssh_keys', create: 'https://gitlab.com/projects/new' },
  { host: 'bitbucket.org', name: 'Bitbucket', keys: 'https://bitbucket.org/account/settings/ssh-keys/', create: 'https://bitbucket.org/repo/create' },
  { host: 'codeberg.org', name: 'Codeberg', keys: 'https://codeberg.org/user/settings/keys', create: 'https://codeberg.org/repo/create' },
  { host: 'gitea.com', name: 'Gitea', keys: 'https://gitea.com/user/settings/keys', create: 'https://gitea.com/repo/create' },
  { host: 'git.sr.ht', name: 'SourceHut', keys: 'https://meta.sr.ht/keys', create: 'https://git.sr.ht/create' },
  { host: 'gitee.com', name: 'Gitee', keys: 'https://gitee.com/profile/sshkeys', create: 'https://gitee.com/projects/new' },
  { host: 'gitcode.com', name: 'GitCode', keys: 'https://gitcode.com', create: 'https://gitcode.com/create' },
  { host: 'dev.azure.com', name: 'Azure DevOps', keys: 'https://dev.azure.com', create: 'https://dev.azure.com' },
  { host: 'git-codecommit.us-east-1.amazonaws.com', name: 'AWS CodeCommit', keys: 'https://console.aws.amazon.com/iam/home#/security_credentials', create: 'https://console.aws.amazon.com/codesuite/codecommit/home', user: 'key ID' },
  { host: 'huggingface.co', name: 'Hugging Face', keys: 'https://huggingface.co/settings/keys', create: 'https://huggingface.co/new' },
  { host: 'git.launchpad.net', name: 'Launchpad', keys: 'https://launchpad.net/~/+editsshkeys', create: 'https://launchpad.net', user: 'name' },
  { host: 'git.code.sf.net', name: 'SourceForge', keys: 'https://sourceforge.net/auth/shell_services', create: 'https://sourceforge.net/create/', user: 'name' },
  { host: 'framagit.org', name: 'Framagit', keys: 'https://framagit.org/-/user_settings/ssh_keys', create: 'https://framagit.org/projects/new' },
  { host: 'salsa.debian.org', name: 'Debian Salsa', keys: 'https://salsa.debian.org/-/user_settings/ssh_keys', create: 'https://salsa.debian.org/projects/new' },
]

const aws = (host: string) => host.match(/^git-codecommit(?:-fips)?\.([\w-]+)\.amazonaws\.com$/)?.[1]
/** CodeCommit has a host for each region. */
const find = (host: string) => hosts.find((h) => h.host === host || (aws(host) && aws(h.host)))
/** The public host behind a name from the SSH config, like github.com-work. */
export const behind = (host: string) =>
  hosts.find((h) => {
    const [before, after] = host.toLowerCase().split(h.host)
    return after !== undefined && !/[a-z0-9]$/.test(before) && !/^[a-z0-9.]/.test(after)
  })?.host ?? host

/** What ssh logs in with at a host that has no user for everyone. */
export const login = (host: string) => find(host)?.user

/** What someone types for a server of their own: only its name, or with a user and a port, or a whole link. */
export function server(text: string) {
  const [, user = '', host = '', port] = text.trim().replace(/^[a-z+]+:\/\//i, '').match(/^(?:([^@/\s]+)@)?([^:/\s]+)(?::(\d+)(?=\/|$))?/) ?? []
  return { user, host: host.toLowerCase(), port: port ? +port : null }
}

/** Where a host lists the emails of an account. */
export const emailPage = (host: string) => (host === 'github.com' ? 'https://github.com/settings/emails' : `https://${host}`)

/** `runs` is the program behind a server with a name of its own, see `hosts::runs`. */
export const keyPage = (host: string, runs?: string | null) =>
  find(host)?.keys ?? `https://${host}${runs === 'gitlab' ? '/-/user_settings/ssh_keys' : runs === 'gitea' ? '/user/settings/keys' : ''}`

/** The host to begin with, before there is a link or an account that says it. */
export const usual = (accounts: { host: string }[]) => (accounts.some((a) => a.host === 'github.com') ? 'github.com' : (accounts[0]?.host ?? 'github.com'))

export const hostName = (host: string) => find(host)?.name ?? host

/** The page of a repo. For some hosts it isn't where git finds it. */
export function web(remote: string) {
  const [host, ...path] = remote.split('/')
  if (host === 'dev.azure.com' && path.length === 3) return `https://${host}/${path[0]}/${path[1]}/_git/${path[2]}`
  if (host === 'git.code.sf.net') return `https://sourceforge.net/${path.join('/')}`
  if (aws(host)) return `https://${aws(host)}.console.aws.amazon.com/codesuite/codecommit/repositories/${path.at(-1)}`
  return `https://${remote}`
}

/** The repos of a user, to find the link of one. */
export const reposPage = (host: string, user?: string | null) =>
  !user || login(host) || host === 'dev.azure.com' ? (find(host)?.create ?? `https://${host}`) : host === 'github.com' ? `https://github.com/${user}?tab=repositories` : `https://${host}/${host === 'git.sr.ht' ? '~' : ''}${user}`

/** Where a host says which key it answers with. */
export const proofPage = (host: string) =>
  host === 'github.com' ? 'https://docs.github.com/en/authentication/keeping-your-account-and-data-secure/githubs-ssh-key-fingerprints' : `https://${host}`

/** Names there are always an owner and a repo. Others, as GitLab, have groups in groups. */
const flat = ['github.com', 'bitbucket.org', 'codeberg.org', 'gitea.com', 'git.sr.ht', 'gitee.com', 'gitcode.com']
const doors: Record<string, string> = {
  'ssh.github.com': 'github.com',
  'altssh.gitlab.com': 'gitlab.com',
  'altssh.bitbucket.org': 'bitbucket.org',
  'ssh.dev.azure.com': 'dev.azure.com',
  'vs-ssh.visualstudio.com': 'dev.azure.com',
  'hf.co': 'huggingface.co',
  'code.launchpad.net': 'git.launchpad.net',
  'sourceforge.net': 'git.code.sf.net',
}

/** The path of a repo in the link of a page, at hosts that write more in it. Null when there is no repo in it. */
function inside(host: string, path: string[]) {
  if (host === 'dev.azure.com') {
    const at = path.indexOf('_git')
    const [org, project] = path[0] === 'v3' ? path.slice(1) : path
    const name = path[0] === 'v3' ? path[3] : at > 0 ? path[at + 1] : path[2]
    return name ? [org, at === 1 ? name : project, name] : null
  }
  if (host === 'huggingface.co') return path.slice(0, /^(datasets|spaces)$/.test(path[0]) ? 3 : 2)
  if (host === 'git.code.sf.net') return path.slice(0, 3)
  if (host === 'git.launchpad.net') return path.includes('+git') ? path.slice(0, path.indexOf('+git') + 2) : path.slice(0, 1)
  if (aws(host)) return path.slice(0, 3)
}

/** Reads what people paste to point at a repo: a link, a page in it, a clone command, or only `ann/shop`, which is on `host` then. */
export function readLink(text: string, host: string) {
  const words = text.trim().split(/\s+/).map((word) => word.replace(/^['"<]+|['">]+$/g, ''))
  // A command can have a branch or a folder with a slash in it before the link.
  const link = words.find((word) => /^([a-z+]+:\/\/|[^/@]+@[^/:]+:)/i.test(word)) ?? words.find((word) => word.includes('/') && !word.startsWith('-'))
  if (!link) return null
  const plain = link.replace(/^[a-z+]+:\/\//i, '').replace(/^[^/@]*@/, '').replace(/[?#].*/, '')
  const [first, ...rest] = plain.replace(/^([\w.-]+):(?:\d+\/)?/, '$1/').split('/').filter(Boolean)
  if (!first) return null
  const known = hosts.some((h) => h.host === first.toLowerCase().replace(/^www\./, ''))
  const short = !known && !/:|@/.test(link) && rest.length === 1
  let at = (short ? host : first.replace(/^www\./i, '')).toLowerCase()
  let path = short ? [first, ...rest] : rest
  const org = at.match(/^([\w-]+)\.visualstudio\.com$/)?.[1]
  if (org && at !== 'vs-ssh.visualstudio.com') [at, path] = ['dev.azure.com', [org, ...path.filter((part) => part !== 'DefaultCollection')]]
  at = doors[at] ?? at
  const own = inside(at, path)
  if (own === null) return null
  if (own) path = own
  else if (flat.includes(at)) path = path.slice(0, 2)
  else {
    const end = path.findIndex((part, i) => part === '-' || (part === 'src' && /^(branch|commit|tag)$/.test(path[i + 1] ?? '')))
    if (end > 0) path = path.slice(0, end)
  }
  if (path.length < 2 || !/[.]|^localhost$/.test(at)) return null
  return { host: at, path: path.join('/').replace(/\.git$/, '') }
}

/** A folder name the way hosts write it in a link. */
export const slug = (name: string) => name.replace(/[^\w.-]+/g, '-').replace(/^[-.]+|[-.]+$/g, '') || 'project'

/** Where you make an empty repo. GitHub fills in the form from the link, private so nothing goes public by accident. */
export const createPage = (host: string, name: string, owner?: string | null) =>
  host === 'github.com'
    ? `https://github.com/new?${new URLSearchParams({ name: slug(name), visibility: 'private', ...(owner && { owner }) })}`
    : (find(host)?.create ?? `https://${host}`)

/** Splits `github.com/acme/shop`. Only another host than GitHub shows up in the owner. A remote that is a path is all owner. */
export function place(remote: string | null) {
  const [, host, owner, name] = remote?.match(/^(\w[\w.-]+)\/(.+)\/([^/]+)$/) ?? [, '', remote ?? '', '']
  return { host, owner: !host || host === 'github.com' ? owner : aws(host) ? hostName(host) : `${host}/${owner}`, name }
}

/** `runs` is the program behind a server with a name of its own. */
const isLab = (host: string, runs?: string | null) => ['gitlab.com', 'framagit.org', 'salsa.debian.org'].includes(host) || /(^|\.)gitlab\./.test(host) || runs === 'gitlab'

/**
 * What a host needs before it trusts what is signed with the key you push with. GitHub wants it a second time, as a signing key.
 * Gitea and Forgejo want you to press Verify beside it. GitLab and Bitbucket take it as it is. Of the others not every one shows signatures.
 */
export const signing = (host: string, runs?: string | null) =>
  host === 'github.com' ? 'twice' : host === 'codeberg.org' || host === 'gitea.com' || runs === 'gitea' ? 'proof' : host === 'bitbucket.org' || isLab(host, runs) ? 'same' : 'none'

/** Where a host takes a GPG key. Others don't show signatures, as far as we know. */
export const gpgPage = (host: string, runs?: string | null) =>
  ({ twice: 'https://github.com/settings/gpg/new', proof: keyPage(host, runs), same: host === 'bitbucket.org' ? 'https://bitbucket.org/account/settings/gpg-keys/' : `https://${host}/-/user_settings/gpg_keys`, none: undefined })[signing(host, runs)]

/** The page of a commit or branch of a remote like github.com/acme/shop, or the one to ask for a pull request. */
export function page(remote: string, what: 'commit' | 'branch' | 'request', name: string, runs?: string | null) {
  const [host] = remote.split('/')
  const id = name.split('/').map(encodeURIComponent).join('/')
  const base = web(remote)
  const q = encodeURIComponent(name)
  if (host === 'dev.azure.com') return { commit: `${base}/commit/${id}`, branch: `${base}?version=GB${q}`, request: `${base}/pullrequestcreate?sourceRef=${q}` }[what]
  if (host === 'huggingface.co') return { commit: `${base}/commit/${id}`, branch: `${base}/tree/${q}`, request: `${base}/discussions` }[what]
  if (host === 'git.launchpad.net') return { commit: `${base}/commit/?id=${id}`, branch: `${base}/log/?h=${q}`, request: base.replace('//git.', '//code.') }[what]
  if (host === 'git.code.sf.net') return { commit: `${base}/ci/${id}`, branch: `${base}/ci/${id}/tree`, request: base }[what]
  if (aws(host)) return { commit: `${base}/commit/${id}`, branch: `${base}/browse/refs/heads/${id}`, request: `${base}/pull-requests` }[what]
  if (host === 'bitbucket.org') return { commit: `${base}/commits/${id}`, branch: `${base}/branch/${id}`, request: `${base}/pull-requests/new?source=${q}` }[what]
  if (isLab(host, runs)) return { commit: `${base}/-/commit/${id}`, branch: `${base}/-/tree/${id}`, request: `${base}/-/merge_requests/new?merge_request%5Bsource_branch%5D=${q}` }[what]
  if (host === 'git.sr.ht') return { commit: `${base}/commit/${id}`, branch: `${base}/tree/${id}`, request: base }[what]
  const tree = host === 'github.com' || host === 'gitee.com' || host === 'gitcode.com' ? 'tree' : 'src/branch'
  return { commit: `${base}/commit/${id}`, branch: `${base}/${tree}/${id}`, request: host === 'github.com' ? `${base}/compare/${id}?expand=1` : host === 'gitee.com' || host === 'gitcode.com' ? `${base}/pulls/new` : `${base}/compare/${id}` }[what]
}
