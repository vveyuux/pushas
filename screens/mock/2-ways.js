// Folders, repos that come in, and everything that goes over the network. `F` changes what happens.

;(() => {
  const T = window.__TAURI_INTERNALS__,
    inner = T.invoke,
    z = (ms) => new Promise((r) => setTimeout(r, ms)),
    H = '/Users/ann/code',
    nm = (p) => p.split('/').pop()
  const F = (window.__F = {
    calls: [],
    pick: H,
    say: true,
    fail: {},
    asked: [],
    heard: {},
    cbs: {},
    mine: [],
    change: {},
    slow: 300,
    tree: {
      // folder -> children: [name, git, files]
      '/Users/ann/code': ['client-work', 'side-projects', 'tea-shop!', 'coffee-shop', 'ideas'],
      '/Users/ann/code/client-work': ['shop!', 'admin!', 'mailer!', 'brand-assets'],
      '/Users/ann/code/client-work/brand-assets': ['logo', 'fonts'],
      '/Users/ann/code/side-projects': ['piano!', 'recipes!', 'weather-station-for-the-garden'],
      '/Users/ann/code/coffee-shop': ['src', 'public'],
      '/Users/ann/code/ideas': [],
    },
    fresh: { files: 214, bytes: 3240000, names: ['index.html', 'src', 'menu.md'], left: ['.env', '.env.local', 'node_modules', 'server.pem'], account: null },
    first: null,
    joined: { how: 'files', came: 12, both: ['README.md', 'src/app.js'], ahead: 0, left: ['.env'] },
    able: [],
    emit(e, payload) {
      for (const h of F.heard[e] ?? []) F.cbs[h]({ event: e, id: 1, payload })
    },
  })
  let n = 1
  T.transformCallback = (f) => {
    F.cbs[++n] = f
    return n
  }
  window.__TAURI_EVENT_PLUGIN_INTERNALS__ = { unregisterListener() {} }
  const kids = (p) => (F.tree[p] ?? []).map((k) => ({ name: k.replace('!', ''), path: p + '/' + k.replace('!', ''), git: k.endsWith('!') }))
  const under = (p) => kids(p).flatMap((k) => (k.git ? [k.path] : under(k.path)))
  const boom = (c) => {
    const list = F.fail[c]
    if (list?.length) {
      const e = list.shift()
      if (e) throw e
    }
  }
  T.invoke = async (c, a, o) => {
    if (c === 'plugin:event|listen') {
      ;(F.heard[a.event] ??= []).push(a.handler)
      return a.handler
    }
    if (c === 'plugin:dialog|open') {
      F.calls.push([c, a])
      return F.pick
    }
    if (c === 'plugin:dialog|message') {
      F.asked.push(a.message)
      return F.say ? (a.buttons?.ok ?? a.buttons?.OkCancelCustom?.[0] ?? 'Yes') : 'No'
    }
    if (/^plugin:opener/.test(c)) {
      F.calls.push([c, a.url ?? a.path ?? a.paths])
      return
    }
    if (
      [
        'push',
        'pull',
        'unshallow',
        'able',
        'use_ssh',
        'clear_own',
        'trust',
        'join',
        'publish',
        'begin',
        'clone_repo',
        'stop_clone',
        'assign',
        'add_repos',
        'check_account',
      ].includes(c)
    )
      F.calls.push([c, a])
    const { repos } = await inner('load'),
      known = [...repos, ...F.mine].map((r) => r.path)
    const find = (p) => F.mine.find((r) => r.path === p)
    if (c === 'browse') {
      const hostOf = (p) => ({ admin: 'gitlab.com', mailer: null, docs: 'git.acme.example', piano: 'bitbucket.org', recipes: 'github.com-home', ...F.on })[nm(p)] ?? (nm(p) === 'mailer' ? null : 'github.com')
      await z(F.slow)
      boom(c)
      const [p] = a.paths,
        one = a.paths.length === 1,
        it = (k) => {
          const all = k.git ? [k.path] : under(k.path),
            fresh = all.filter((x) => !known.includes(x))
          return {
            path: k.path,
            name: k.name,
            git: !!k.git,
            repos: fresh.map((x) => ({ name: nm(x), path: x, host: hostOf(x) })),
            listed: all.length - fresh.length,
            start: !all.length,
          }
        }
      const own = F.repo?.includes(p),
        e = (one && !own ? kids(p) : a.paths.map((p) => ({ path: p, name: nm(p), git: own }))).map(it).sort((x, y) => !x.repos.length - !y.repos.length)
      return {
        path: one ? p : '',
        name: one ? nm(p) : '',
        inside: F.inside ?? null,
        start: one && !own && !F.inside,
        project: !!F.project?.includes(p),
        entries: e,
      }
    }
    if (c === 'look') {
      boom(c)
      return structuredClone(F.fresh)
    }
    if (c === 'first') return structuredClone(F.first)
    if (c === 'begin') {
      await z(300)
      boom(c)
      F.mine.push({ path: a.path, name: nm(a.path), remote: null, account: a.account, folder: null, problem: null, email: 'ann@work.example', inside: [] })
      return
    }
    if (c === 'publish') {
      await z(500)
      boom(c)
      const r = find(a.path)
      if (r) r.remote = a.link
      else F.change[a.path] = { remote: a.link }
      return
    }
    if (c === 'join') {
      await z(600)
      boom(c)
      const r =
        find(a.path) ??
        (F.mine.push({ path: a.path, name: nm(a.path), account: a.account, folder: null, problem: null, email: 'ann@work.example', inside: [] }), find(a.path))
      r.remote = a.link
      r.ahead = F.joined.ahead
      return structuredClone(F.joined)
    }
    if (c === 'clone_repo') {
      boom(c)
      F.stop = false
      for (const s of F.steps ?? [0, 8, 23, 41, 64, 86, 100]) {
        if (F.stop) throw '[stopped] Stopped.'
        F.emit('clone', { share: s, size: (s * 0.62).toFixed(1) + ' MB', unpacking: s === 100 })
        await z(F.pace ?? 160)
      }
      F.mine.push({ path: a.to, name: nm(a.to), remote: a.link, account: a.account, folder: null, problem: null, email: 'ann@work.example', inside: [] })
      return F.whole ?? true
    }
    if (c === 'stop_clone') {
      F.stop = true
      return
    }
    if (c === 'able') {
      await z(F.late ?? 150)
      return F.able
    }
    if (c === 'push') {
      await z(F.net ?? 500)
      boom(c)
      F.change[a.path] = { ...F.change[a.path], ahead: 0 }
      return
    }
    if (c === 'pull') {
      await z(F.net ?? 500)
      boom(c)
      const k = F.change[a.path]?.behind ?? 0
      F.change[a.path] = { ...F.change[a.path], behind: 0 }
      return k
    }
    if (['unshallow', 'use_ssh', 'clear_own', 'trust'].includes(c)) {
      await z(200)
      boom(c)
      if (c !== 'unshallow') F.change[a.path] = { ...F.change[a.path], problem: null, remedy: null }
      return
    }
    if (c === 'check_account') {
      await z(300)
      boom(c)
      return 'Connected to github.com as ann-acme.'
    }
    if (c === 'add_repos') {
      F.mine.push(
        ...a.paths.map((p) => ({ path: p, name: nm(p), remote: null, account: F.had?.[p] ?? null, folder: null, problem: null, email: 'ann@example.com', inside: [] })),
      )
      return a.paths.filter((p) => F.had?.[p]).map((p) => [p, F.had[p]])
    }
    if (c === 'assign') {
      for (const r of F.mine) if (a.paths.includes(r.path)) r.account = a.account
    }
    if (c === 'stamp') return JSON.stringify([F.mine, F.change])
    const r = await inner(c, a, o)
    if (c === 'load') {
      r.gone ??= []
      r.folders ??= F.folders ?? {}
      r.repos.push(...structuredClone(F.mine))
      for (const x of r.repos) {
        x.ahead ??= 0
        x.behind ??= 0
        x.own ??= []
        Object.assign(x, F.change[x.path])
      }
      if (F.accounts) r.accounts = F.accounts(r.accounts)
      if (F.bare) r.repos = structuredClone(F.mine)
    }
    return r
  }
  const C = '/Users/ann/code/'
  if (sessionStorage.bare) {
    F.bare = true
    F.accounts = (l) => l.slice(0, 2).map((a) => ({ ...a, unsure: false }))
  }
  F.change = {
    [C + 'billing-api']: { ahead: 3 },
    [C + 'search-worker']: { ahead: 3 },
    [C + 'design-tokens']: { behind: 2 },
    [C + 'mobile-app']: { remedy: 'host', problem: 'This repo is on gitlab.com, but Work is a github.com account.' },
    [C + 'landing-page']: { remedy: 'ssh', problem: "Pushes over HTTPS, so Client with a very long name's key isn't used." },
    [C + 'dotfiles']: {
      remedy: 'own',
      own: ['user.email = ann@old.example', 'core.sshCommand = ssh -i ~/.ssh/old'],
      problem: "This repo's own settings override Personal.",
    },
  }
})()
