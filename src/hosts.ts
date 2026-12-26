/** Public hosts that take pushes as git@host, checked in December 2026. */
export const hosts = [
  { host: 'github.com', name: 'GitHub', keys: 'https://github.com/settings/ssh/new' },
  { host: 'gitlab.com', name: 'GitLab', keys: 'https://gitlab.com/-/user_settings/ssh_keys' },
  { host: 'bitbucket.org', name: 'Bitbucket', keys: 'https://bitbucket.org/account/settings/ssh-keys/' },
  { host: 'codeberg.org', name: 'Codeberg', keys: 'https://codeberg.org/user/settings/keys' },
  { host: 'gitea.com', name: 'Gitea', keys: 'https://gitea.com/user/settings/keys' },
  { host: 'git.sr.ht', name: 'SourceHut', keys: 'https://meta.sr.ht/keys' },
  { host: 'gitee.com', name: 'Gitee', keys: 'https://gitee.com/profile/sshkeys' },
  { host: 'gitcode.com', name: 'GitCode', keys: 'https://gitcode.com' },
  { host: 'framagit.org', name: 'Framagit', keys: 'https://framagit.org/-/user_settings/ssh_keys' },
  { host: 'salsa.debian.org', name: 'Debian Salsa', keys: 'https://salsa.debian.org/-/user_settings/ssh_keys' },
]

/** Where a host lists the emails of an account. */
export const emailPage = (host: string) => (host === 'github.com' ? 'https://github.com/settings/emails' : `https://${host}`)

export const keyPage = (host: string) => hosts.find((h) => h.host === host)?.keys ?? `https://${host}`

/** Splits `github.com/acme/shop`. Only another host than GitHub shows up in the owner. A remote that is a path is all owner. */
export function place(remote: string | null) {
  const [, host, owner, name] = remote?.match(/^(\w[\w.-]+)\/(.+)\/([^/]+)$/) ?? [, '', remote ?? '', '']
  return { host, owner: !host || host === 'github.com' ? owner : `${host}/${owner}`, name }
}
