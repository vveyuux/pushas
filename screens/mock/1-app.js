// What Rust would answer: ten repos, three accounts, and a year of commits. All of it is made up.
if (!sessionStorage.getItem('keep')) localStorage.setItem('version', __version)
localStorage.setItem('language', __language)
;(() => {
  const names = [
    'billing-api',
    'checkout-web',
    'design-tokens',
    'dotfiles',
    'infra-terraform',
    'landing-page',
    'mobile-app',
    'notes',
    'recipe-box',
    'search-worker',
  ]
  const acc = (id, label, color, username) => ({
    id,
    label,
    color,
    name: 'Ann Lee',
    email: id === 'work' ? 'ann@work.example' : `ann@${id}.example`,
    host: 'github.com',
    key: `/Users/ann/.ssh/pushas_${id}`,
    username,
    unsure: id === 'work',
    twin: null,
    public_key: 'ssh-ed25519 AAAA ann',
  })
  const empty = location.hash === '#empty'
  const db = {
    accounts: empty
      ? []
      : [
          acc('work', 'Work', '#3d6df2', 'ann-acme'),
          acc('home', 'Personal', '#1fa37a', 'annlee'),
          acc('client', 'Client with a very long name', '#8f5bea', null),
        ],
    repos: empty
      ? []
      : names.map((n, i) => ({
          path: `/Users/ann/code/${n}`,
          name: n,
          remote: i === 7 ? null : `github.com/${i % 2 ? 'annlee' : 'acme'}/${n}`,
          account: ['work', 'work', 'home', 'home', null, 'client', 'work', null, null, 'work'][i],
          email: [0, 1, 6, 9].includes(i) ? 'ann@work.example' : [2, 3].includes(i) ? 'ann@personal.example' : 'ann@example.com',
          inside: i === 1 ? ['/Users/ann/code/checkout-web/ui', '/Users/ann/code/checkout-web/api'] : [],
          problem: i === 6 ? 'This repo is on gitlab.com, but Work is a github.com account.' : null,
        })),
    keys: ['/Users/ann/.ssh/id_ed25519'],
    default_name: 'Ann Lee',
    default_email: 'ann@example.com',
    dir: '/Users/ann/Library/Application Support/app.pushas.desktop',
  }
  window.__calls = []
  window.__TAURI_INTERNALS__ = {
    metadata: { currentWindow: { label: 'main' }, currentWebview: { label: 'main' } },
    transformCallback: () => 0,
    invoke: async (cmd, args) => {
      window.__calls.push([cmd, args])
      if (cmd === 'load') return structuredClone(db)
      if (cmd === 'activity') {
        const o = {}
        if (!empty)
          [3, 5, 2, 0, 0, 4, 6, 7, 3, 1, 0, 0, 2, 5, 8, 6, 4, 0, 1, 3, 4, 2, 6, 5, 0, 0, 3, 7, 4, 2].forEach((n, i) => {
            const d = new Date()
            d.setDate(d.getDate() - 29 + i)
            const w = [1, 6, 7, 14, 15, 16].includes(i) ? 1 + (i % 3) : 0
            if (n) {
              const k = Math.min(w, n),
                m = n - k,
                a = Math.floor((m * (i % 3)) / 2.5)
              o[d.toLocaleDateString('sv')] = { work: m - a, home: a, wrong: k }
            }
          })
        return o
      }
      if (cmd === 'plugin:dialog|open') return '/Users/ann/code'
      if (cmd === 'losing') return { unknown: false, linked: false, commits: 0, changes: 0, stashes: 0, modules: [], inside: [] }
      if (cmd === 'browse') {
        await new Promise((r) => setTimeout(r, 300))
        const [path] = args.paths,
          kids = {
            '/Users/ann/code': [
              ['client-work', ['shop', 'admin', 'mailer', 'docs']],
              ['side-projects', ['piano', 'recipes', 'weather']],
              ['open-source', ['tinygit', 'zsh-tools']],
              ['archive', ['old-site']],
              ['ideas', []],
            ],
          }[path]
        const hostOf = (p) => ({ admin: 'gitlab.com', mailer: null, docs: 'git.acme.example', piano: 'bitbucket.org', recipes: 'github.com-home' })[p.split('/').pop()] ?? (/mailer/.test(p) ? null : 'github.com')
        const it = (p, name, git, rs) => ({
          path: p,
          name,
          git,
          repos: rs.map((x) => ({ name: x.split('/').pop(), path: x, host: hostOf(x) })),
          listed: 0,
          start: !git && !rs.length,
        })
        const all = {}
        for (const [k, rs] of [
          ['client-work', ['shop', 'admin', 'mailer', 'docs']],
          ['side-projects', ['piano', 'recipes', 'weather']],
          ['open-source', ['tinygit', 'zsh-tools']],
          ['archive', ['old-site']],
        ])
          all['/Users/ann/code/' + k] = rs
        const entries = kids
          ? kids.map(([k, rs]) =>
              it(
                path + '/' + k,
                k,
                false,
                rs.map((r) => path + '/' + k + '/' + r),
              ),
            )
          : (all[path] ?? []).map((r) => it(path + '/' + r, r, true, [path + '/' + r]))
        return { path, name: path.split('/').pop(), inside: null, start: true, project: false, entries }
      }
      if (cmd === 'add_repos') {
        for (const p of args.paths)
          db.repos.push({ path: p, name: p.split('/').pop(), remote: null, account: null, problem: null, email: 'ann@example.com', inside: [] })
        return []
      }
      if (cmd === 'measure') {
        const i = db.repos.findIndex((r) => r.path === args.path)
        await new Promise((r) => setTimeout(r, 250 + (i % 4) * 180))
        const t = [1.9e9, 3.4e9, 120e6, 18e6, 640e6, 2.2e9, 4.8e9, 900e3, 310e6, 1.1e9][i % 10]
        return { total: t, git: t * 0.12, rebuildable: t * 0.7 }
      }
      if (cmd === 'assign') {
        for (const r of db.repos) if (args.paths.includes(r.path)) r.account = args.account
        for (const r of db.repos) r.inside = r.inside.filter((p) => !db.repos.some((x) => x.path === p))
        return
      }
      if (cmd === 'save_account') {
        const a = { ...args.account, id: 'n' + db.accounts.length, key: '/k', public_key: 'ssh-ed25519 AAAA' }
        db.accounts.push(a)
        return a.id
      }
      if (cmd === 'sort_accounts') {
        db.accounts.sort((a, b) => args.ids.indexOf(a.id) - args.ids.indexOf(b.id))
        return
      }
      if (cmd === 'confirm_email') {
        db.accounts.find((a) => a.id === args.id).unsure = false
        return
      }
      if (cmd === 'check_account') await new Promise((r) => setTimeout(r, 500))
      if (cmd === 'check_account')
        throw "github.com doesn't know this key yet. Add the public key to your account, then check again. If the key has a passphrase, run ssh-add first."
    },
  }
})()

localStorage.setItem('sound', 'off')
localStorage.removeItem('span')
;(() => {
  const T = window.__TAURI_INTERNALS__,
    inner = T.invoke
  const W = 'ann@work.example',
    H = 'ann@home.example',
    D = 'ann@example.com',
    X = 'sam@acme.example'
  const pad = (n) => `${n}`.padStart(2, '0'),
    key = (back) => {
      const d = new Date()
      d.setHours(12)
      d.setDate(d.getDate() - back)
      return `${d.getFullYear()}-${pad(d.getMonth() + 1)}-${pad(d.getDate())}`
    }
  const rnd = (n) => {
    const x = Math.sin(n * 127.1) * 43758.5453
    return x - Math.floor(x)
  }
  const words = [
    'Fix the retry loop when the bank answers late',
    'Add invoice export',
    'Rename total to amount',
    'Speed up the first load',
    'Test refunds with two currencies',
    'Remove the old login page',
    'Move colors into tokens',
    'Handle an empty cart',
    'Write the release notes',
    'Update dependencies',
  ]
  const own = (i) => [W, W, H, H, D, D, W, 'ann@client.example', D, W][i] ?? D
  const count = (i, back) => {
    const busy = rnd(back * 3 + 1) > 0.35 ? 1 : 0
    return busy && rnd(back * 17 + i) > 0.62 ? Math.ceil(rnd(back + i * 5) * (back === 3 ? 14 : 5)) : 0
  }
  const mail = (i, back, n) => (i < 7 && i !== 4 && i !== 5 && rnd(back * 31 + i + n) > 0.97 ? (own(i) === W ? H : W) : own(i))
  const day = (i, back) =>
    Array.from({ length: count(i, back) }, (_, n) => ({
      id: `${i}-${back}-${n}`.padEnd(40, 'a'),
      parents: [],
      day: key(back),
      time: `${pad(18 - n)}:${pad(Math.floor(rnd(n + back) * 60))}`,
      name: 'Ann Lee',
      email: mail(i, back, n),
      refs: '',
      subject: words[Math.floor(rnd(back * 7 + n + i) * 10)],
    }))
  T.invoke = async (cmd, args) => {
    if (!['commits', 'commits_on', 'graph', 'latest'].includes(cmd)) return inner(cmd, args)
    const { repos } = await inner('load')
    // The last ones by name committed last, but one never did.
    if (cmd === 'latest') return Object.fromEntries(repos.map((r, i) => [r.path, i === 2 ? 0 : 1_700_000_000 + i * 60]))
    if (cmd === 'commits') {
      await new Promise((r) => setTimeout(r, 200))
      return Object.fromEntries(
        repos.map((r, i) => {
          const o = {}
          for (let b = 0; b < args.days; b++)
            for (const c of day(i, b)) {
              o[c.day] ??= {}
              o[c.day][c.email] = (o[c.day][c.email] ?? 0) + 1
            }
          return [r.path, o]
        }),
      )
    }
    if (cmd === 'commits_on') {
      await new Promise((r) => setTimeout(r, 90))
      const out = {}
      repos.forEach((r, i) => {
        for (let b = 0; b < 372; b++)
          if (key(b) === args.day) {
            const c = day(i, b)
            if (c.length) out[r.path] = c
          }
      })
      return out
    }
    if (args.path.endsWith('notes')) return []
    // Oldest first: work happens on main and up to four branches that start and merge again.
    const heads = [null],
      all = []
    const size = args.path.endsWith('search-worker') ? 3000 : 260
    for (let n = 0; n < size; n++) {
      const r = rnd(n * 13 + 5)
      let at = Math.floor(rnd(n * 7) * heads.length),
        parents = heads[at] ? [heads[at]] : []
      if (heads.length < 5 && r > 0.86 && heads[0]) {
        heads.push(heads[0])
        at = heads.length - 1
        parents = [heads[0]]
      }
      let subject = words[Math.floor(rnd(n + 3) * 10)],
        gone = 0
      if (heads.length > 1 && r < 0.13 && n > 8) {
        at = 0
        gone = 1 + Math.floor(rnd(n) * (heads.length - 1))
        if (heads[gone] !== heads[0]) {
          parents = [heads[0], heads[gone]]
          subject = `Merge branch 'feature-${gone}'`
        }
      }
      const id = n.toString(16).padStart(7, '0') + 'b'.repeat(33),
        back = Math.floor((size - 1 - n) / 9)
      all.push({
        id,
        parents,
        day: key(back),
        time: `${pad(9 + (n % 9))}:${pad((n * 7) % 60)}`,
        name: at % 2 ? 'Sam Okafor' : 'Ann Lee',
        email: at % 2 ? X : n % 17 === 4 ? H : W,
        refs: '',
        subject,
      })
      heads[at] = id
      if (gone) heads.splice(gone, 1)
    }
    all.reverse()
    all[0].refs = 'HEAD -> refs/heads/main, refs/remotes/origin/main, refs/remotes/origin/HEAD'
    heads.slice(1).forEach((h, i) => {
      const c = all.find((c) => c.id === h)
      if (c !== all[0]) c.refs = `refs/heads/feature-${i + 1}`
    })
    all[30].refs = 'tag: refs/tags/v1.4.0'
    return all
  }
})()

;(() => {
  // descriptions and files
  const T = window.__TAURI_INTERNALS__,
    inner = T.invoke
  const files = [
    'src/App.svelte',
    'src/pages/billing/InvoiceTable.svelte',
    'server/src/main/java/com/acme/billing/service/InvoiceExportService.java',
    'README.md',
    'Makefile',
    'docs/old name.txt',
    'public/logo.png',
    'src/lib/money.ts',
  ]
  const at = (id) => parseInt(id.slice(0, 6), 16)
  const body = (id) =>
    at(id) % 3
      ? 'The bank sometimes answers after the timeout, so the retry loop started a second payment.\n\nNow the loop waits for the first answer. Refunds use the same path, so they are covered too.\n\nCo-Authored-By: Claude <noreply@anthropic.com>'
      : ''
  const some = (id) => files.filter((_, i) => (at(id) >> i) & 1)
  T.invoke = async (cmd, args) => {
    if (cmd === 'detail') {
      await new Promise((r) => setTimeout(r, 15))
      window.__details = (window.__details ?? 0) + 1
      return {
        body: body(args.id),
        files: some(args.id).map((path, i) =>
          path.endsWith('png') ? { path, added: null, removed: null } : { path, added: (at(args.id) >> i) % 40, removed: (at(args.id) >> (i + 3)) % 15 },
        ),
      }
    }
    if (cmd === 'texts') {
      await new Promise((r) => setTimeout(r, 290))
      const all = await inner('graph', args)
      return Object.fromEntries(all.map((c) => [c.id, { body: body(c.id), files: c.parents.length > 1 ? [] : some(c.id) }]))
    }
    return inner(cmd, args)
  }
})()

window.__menu = async (name) => {
  const z = (ms) => new Promise((r) => setTimeout(r, ms))
  const b = document.querySelector('nav .sliders').closest('button')
  b.click()
  await z(60)
  const o = document.querySelector(`nav [role=option] .item.${name}`)
  if (!o) return false
  o.closest('[role=option]').click()
  return true
}

;(() => {
  // automatic accounts, fixing and updates
  const T = window.__TAURI_INTERNALS__,
    inner = T.invoke
  const R = (window.__rules = { folders: {}, guard: false, fixed: false, version: sessionStorage.getItem('v') && '0.2.0' })
  const W = 'ann@work.example',
    H = 'ann@home.example'
  const inside = (path) =>
    Object.keys(R.folders)
      .sort()
      .reverse()
      .find((f) => path.startsWith(f + '/'))
  T.invoke = async (cmd, args) => {
    if (cmd === 'load') {
      const s = await inner(cmd, args)
      for (const r of s.repos) {
        r.folder = R.folders[inside(r.path)] ?? null
        r.account ??= r.folder
        if (R.guard && !r.account) r.email = ''
      }
      return { ...s, folders: { ...R.folders }, guard: R.guard }
    }
    if (cmd === 'set_folder') {
      window.__calls.push([cmd, args])
      if (args.account) R.folders[args.path] = args.account
      else delete R.folders[args.path]
      return
    }
    if (cmd === 'set_guard') {
      window.__calls.push([cmd, args])
      if (R.refuse)
        throw 'Your .gitconfig already sets accounts with includeIf, and this would block those repos too. Choose their folders here first and remove the includeIf lines.'
      R.guard = args.on
      return
    }
    if (cmd === 'find_update') return R.version
    if (cmd === 'install_update') {
      await new Promise((r) => setTimeout(r, 1500))
      throw "Can't update: no connection"
    }
    if (cmd === 'plugin:dialog|message' || cmd === 'plugin:dialog|ask') {
      window.__asked = args
      return R.answer ?? 'Ok'
    }
    if (cmd === 'graph') {
      const all = await inner(cmd, args)
      if (R.fixed) for (const c of all.slice(0, 40)) if (c.email === H) c.email = W
      return all
    }
    if (cmd === 'fixable') {
      const all = await T.invoke('graph', args)
      return {
        ids: R.fixed
          ? []
          : all
              .slice(0, 40)
              .filter((c) => c.email === H)
              .map((c) => c.id),
        signed: 2,
        submodule: false,
      }
    }
    if (cmd === 'fix') {
      window.__calls.push([cmd, args])
      await new Promise((r) => setTimeout(r, 400))
      if (R.stuck) throw 'Finish the merge, rebase or bisect in this repo first.'
      const n = (await T.invoke('fixable', args)).ids.length
      R.fixed = true
      return n
    }
    return inner(cmd, args)
  }
})()

;(() => {
  const T = window.__TAURI_INTERNALS__,
    inner = T.invoke
  T.invoke = async (c, a) =>
    c === 'check_account' && window.__good ? (await new Promise((r) => setTimeout(r, 200)), 'github.com knows this key as annlee.') : inner(c, a)
})()

;(() => {
  const T = window.__TAURI_INTERNALS__,
    inner = T.invoke
  T.invoke = async (c, a) => {
    const r = await inner(c, a)
    return c === 'graph' ? r.slice(a.skip ?? 0, (a.skip ?? 0) + 3000) : r
  }
})()

;(() => {
  // every commit ever: what the last 30 days have can be fixed
  if (!sessionStorage.getItem('review')) localStorage.setItem('checked', 'on')
  const T = window.__TAURI_INTERNALS__,
    inner = T.invoke,
    P = (window.__past = { others: {}, calls: [] })
  const sum = (days) => {
    const n = {}
    for (const d of Object.values(days ?? {})) for (const e in d) n[e.toLowerCase()] = (n[e.toLowerCase()] ?? 0) + d[e]
    return n
  }
  T.invoke = async (cmd, args) => {
    if (cmd === 'load') {
      const r = await inner(cmd, args)
      return r && { ...r, others: { ...P.others } }
    }
    if (cmd === 'set_emails') {
      P.calls.push(args.emails)
      P.others = { ...args.emails }
      return
    }
    if (cmd !== 'past') return inner(cmd, args)
    const all = (await T.invoke('commits', { days: 372 }).catch(() => ({}))) ?? {},
      month = (await T.invoke('commits', { days: 30 }).catch(() => ({}))) ?? {},
      out = {}
    for (const path in all) {
      const a = sum(all[path]),
        m = sum(month[path])
      out[path] = Object.fromEntries(Object.entries(a).map(([e, n]) => [e, [n, Math.min(n, m[e] ?? 0)]]))
    }
    const paths = Object.keys(out)
    if (P.stranger) {
      out[paths[0]]['ann@old.example'] = [80, 3]
      out[paths[1]]['ann@old.example'] = [6, 0]
    }
    if (P.clean) {
      const { repos, accounts } = await T.invoke('load')
      for (const r of repos) {
        const a = accounts.find((a) => a.id === r.account)
        if (a) out[r.path] = { [a.email.toLowerCase()]: [120, 3] }
      }
    }
    return out
  }
  if (sessionStorage.getItem('review')) {
    P.stranger = sessionStorage.getItem('review') === 'ask'
    P.clean = sessionStorage.getItem('review') === 'clean'
  }
})()

;(() => {
  const seen = new WeakSet()
  const look = async () => {
    for (const d of document.querySelectorAll('dialog.ask[open]')) {
      if (seen.has(d) || window.__byHand) continue
      seen.add(d)
      await new Promise((r) => setTimeout(r, 60))
      const b = [...d.querySelectorAll('footer .button')],
        [no, ok] = b.map((x) => x.textContent.trim())
      const r = await window.__TAURI_INTERNALS__.invoke('plugin:dialog|message', {
        message: d.querySelector('p').textContent,
        title: d.querySelector('h2').textContent,
        kind: b[1].classList.contains('danger') ? 'warning' : undefined,
        buttons: { ok, cancel: no },
      })
      b[r === ok || r === true || r === 'Ok' ? 1 : 0].click()
    }
  }
  new MutationObserver(look).observe(document, { childList: true, subtree: true, attributes: true, attributeFilter: ['open'] })
})()
