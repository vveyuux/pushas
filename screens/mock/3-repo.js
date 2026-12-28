// A repo you can work in: stage, commit, branches, stashes, conflicts. `W` is its state.

;(() => {
  const si = setInterval,
    dn = Date.now.bind(Date)
  window.setInterval = (f, ms, ...a) => si(f, ms === 30000 ? 300 : ms, ...a)
  Date.now = () => dn() + (window.__F?.skew ?? 0)
  const T = window.__TAURI_INTERNALS__,
    inner = T.invoke,
    F = window.__F,
    z = (ms) => new Promise((r) => setTimeout(r, ms)),
    it = (path, kind, from = null, repo = false) => ({ path, kind, from, repo })
  const id = (n) => n.toString(16).padStart(40, 'c'),
    now = Math.floor(Date.now() / 1000)
  const W = (window.__W = {
    acts: [],
    fail: [],
    work: {
      branch: 'main',
      head: id(1),
      upstream: 'origin/main',
      staged: [it('src/cart/total.ts', 'M'), it('src/cart/refund.ts', 'A')],
      changed: [
        it('src/App.svelte', 'M'),
        it('src/pages/checkout/PaymentMethodPicker.svelte', 'M'),
        it('docs/old-prices.md', 'D'),
        it('public/logo.png', 'M'),
        it('src/lib/ร้าน กาแฟ.ts', '?'),
      ],
      clash: [],
      halfway: null,
      last: { subject: 'Add invoice export', body: '', pushed: false },
      lfs: [],
      no_lfs: false,
    },
    refs: {
      branches: [
        ['main', 'origin/main', 3, 0],
        ['feature/refunds', 'origin/feature/refunds', 1, 2],
        ['feature/very-long-name-for-the-new-checkout-page', '', 0, 0],
        ['fix/late-bank', 'origin/fix/late-bank', 0, 0],
      ].map(([name, upstream, ahead, behind], i) => ({
        name,
        id: id(i + 1),
        upstream,
        ahead,
        behind,
        gone: i === 3,
        at: now - i * 9e4,
        subject: 'Add invoice export',
        elsewhere: false,
      })),
      remotes: [
        {
          name: 'origin',
          url: 'git@github.com:acme/billing-api.git',
          branches: ['main', 'feature/refunds', 'feature/exports'].map((name, i) => ({ name, id: id(i + 1), at: now })),
        },
      ],
      tags: ['v1.4.0', 'v1.3.2', 'v1.3.1'].map((name, i) => ({ name, id: id(i + 5), at: now })),
      stashes: [
        { id: id(90), message: 'On main: Try the new font', at: now, new: null },
        { id: id(91), message: 'WIP on feature/refunds: 1234567 Test refunds', at: now, new: null },
      ],
      trees: [],
      modules: [],
      rebases: false,
      short: false,
      only: null,
    },
    text: {
      old: 41,
      new: 41,
      title: 'export function total(cart: Cart) {',
      text: ' export function total(cart: Cart) {\n-  const sum = cart.items.reduce((sum, item) => sum + item.price, 0)\n-  return sum\n+  const sum = cart.items.reduce((sum, item) => sum + item.price * item.count, 0)\n+  return round(sum - cart.discount)\n }\n \n',
    },
    clash: {
      kind: 'text',
      seen: 'a',
      ours: true,
      theirs: true,
      parts: [
        { same: Array.from({ length: 24 }, (_, i) => `line ${i + 1}\n`).join('') },
        { ours: 'const timeout = 30_000\n', base: null, theirs: 'const timeout = settings.timeout ?? 10_000\nconst tries = 3\n' },
        { same: '\nexport async function pay() {\n' },
        { ours: '  return bank.pay(order)\n', base: null, theirs: '' },
        { same: '}\n' },
      ],
    },
  })
  const draft = (n, subject, body = '', email = 'ann@acme.dev', name = 'Ann Lee', pushed = false) => ({
    id: id(n),
    subject,
    body,
    name,
    email,
    at: now - n * 5400,
    pushed,
    root: false,
    near: n === 2 || n === 4,
  })
  W.tree = (path, branch, o = {}) => ({ path, branch, id: id(2), main: false, here: false, locked: false, gone: false, ...o })
  W.template = { text: '', hint: '' }
  W.shim = { file: null, fixed: false, line: null }
  W.offers = [
    {
      label: 'Studio',
      color: '#8f5bea',
      name: 'Ann Lee',
      email: 'ann@studio.example',
      host: 'gitlab.com',
      twin: null,
      dirs: [
        { path: '/Users/ann/code/studio', there: true, taken: null },
        { path: '/Users/ann/code/studio-old-projects-from-last-year', there: false, taken: null },
      ],
    },
    {
      label: 'Work',
      color: '#3d6df2',
      name: 'Ann Lee',
      email: 'ann@work.example',
      host: 'github.com',
      twin: 'w',
      dirs: [
        { path: '/Users/ann/code/work', there: true, taken: 'Personal' },
        { path: '/Users/ann/work', there: true, taken: null },
      ],
    },
    { label: 'Personal', color: '#1fa37a', name: 'Ann', email: 'ann@home.example', host: 'github.com', twin: 'p', dirs: [] },
  ]
  W.people = [
    ['Bo Chan', 'bo@acme.dev'],
    ['Ann Lee', 'ann@work.example'],
    ['ซี มูน', 'cy@acme.dev'],
    ['Dee Rivera-Montgomery of the design team', 'dee.rivera.montgomery@design.acme.example'],
    ['dependabot[bot]', '49699333+dependabot[bot]@users.noreply.github.com'],
  ].map(([name, email]) => ({ name, email }))
  W.finished = [
    ['fix/late-bank', 'merged', 0, 'Tell the bank about late payments'],
    ['feature/exports-as-one-file', 'squashed', 4, 'Export invoices'],
    ['fix/typo', 'gone', 0, 'Fix a typo'],
    ['feature/new-font', 'gone', 3, 'Try the new font on every page of the shop'],
    ['feature/just-started', 'same', 0, 'Add invoice export'],
    ['feature/refunds', 'merged', 0, 'Test refunds'],
  ].map(([name, why, alone, subject], i) => ({ name, id: id(i + 20), at: now - i * 9e4, subject, why, alone, open: name === 'feature/refunds' }))
  W.places = [
    ['commit', '', 0],
    ['checkout', 'moving from feature/refunds to main', 0],
    ['amend', 'x', 1],
    ['commit', 'x', 1],
    ['rebase', 'returning to refs/heads/main', 0],
    ['reset', 'moving to HEAD~2', 0],
    ['commit', 'x', 1],
    ['pull', 'Fast-forward', 0],
    ['clone', 'from github.com:acme/billing-api.git', 0],
  ].map(([how, said, lost], i) => ({
    id: id(i + 1),
    at: now - i * i * 4e3 - 60,
    how,
    said,
    subject: ['Add invoice export', 'Test refunds', 'Round the total to two places, and count every item in the cart', 'wip', 'Show the bank fee'][i % 5],
    lost: !!lost,
  }))
  W.hunt = (said, among, left, found = null) => {
    W.work.branch = ''
    W.work.halfway = { what: 'bisect', ours: 'main', theirs: '', at: 0, of: 0, abort: true, hunt: { said, among, left, found } }
  }
  W.drafts = [
    draft(1, 'Fix a typo'),
    draft(2, 'Add invoice export', 'Exports every invoice of a month as one file.'),
    draft(3, 'wip'),
    draft(4, 'Round the total to two places, and count every item in the cart'),
    draft(5, 'Test refunds', '', 'bo@acme.dev', 'Bo Chan', true),
    draft(6, 'Show the bank fee', '', 'ann@acme.dev', 'Ann Lee', true),
  ]
  W.forced = {
    branch: 'main',
    there: id(70),
    main: true,
    coming: 3,
    leaving: [
      { id: id(70), subject: 'Add a discount code', name: 'Bo Chan', email: 'bo@acme.dev', again: false },
      { id: id(71), subject: 'Add invoice export', name: 'Ann Lee', email: 'ann@acme.dev', again: true },
      { id: id(72), subject: 'Fix a typo', name: 'Ann Lee', email: 'ann@acme.dev', again: true },
    ],
  }
  W.coming = {
    own: 0,
    count: 3,
    always: false,
    commits: [
      ['Test refunds', '', 'Bo Chan', 'bo@acme.dev'],
      ['Refund an order in parts', 'The bank wants one call for each part.', 'Ann Lee', 'ann@work.example'],
      ['Show refunds on the invoice', '', 'Ann Lee', 'ann@work.example'],
    ].map(([subject, body, name, email]) => ({ subject, body, name, email })),
  }
  const take = (from, to, files, kind) => {
    const set = new Set(files),
      got = W.work[from].filter((x) => set.has(x.path)),
      names = new Set(got.map((x) => x.path))
    W.work[from] = W.work[from].filter((x) => !names.has(x.path))
    W.work[to] = [...W.work[to].filter((y) => !names.has(y.path)), ...got.map((x) => (kind ? { ...x, kind: kind(x.kind) } : x))].sort((a, b) =>
      a.path < b.path ? -1 : 1,
    )
  }
  const does = {
    stage: (a) => take('changed', 'staged', a.files, (k) => (k === '?' ? 'A' : k)),
    unstage: (a) => take('staged', 'changed', a.files, (k) => (k === 'A' ? '?' : k)),
    discard: (a) => {
      W.work.changed = W.work.changed.filter((x) => !a.files.includes(x.path))
    },
    commit: (a) => {
      W.work.staged = []
      W.work.last = { subject: a.message.split('\n')[0], body: '', pushed: false }
    },
    ignore: (a) => {
      for (const o of a.what) {
        const hit = (p) => o.file === p || (o.folder && p.startsWith(o.folder + '/')) || (o.kind && p.endsWith('.' + o.kind))
        W.work.changed = W.work.changed.filter((x) => !(hit(x.path) && (x.kind === '?' || a.untrack)))
      }
      return { act: 'heed', lines: ['x'], files: [] }
    },
    big: (a) => {
      const line = a.kind ? `*.${a.file.split('.').pop()}` : a.file
      W.work.lfs = [...W.work.lfs, line]
      return { act: 'small', lines: [line], files: [], staged: true }
    },
    small: (a) => {
      W.work.lfs = W.work.lfs.filter((l) => !a.lines.includes(l))
    },
    stash: (a) => {
      const f = a.files?.length ? new Set(a.files) : null
      W.work.staged = W.work.staged.filter((x) => f && !f.has(x.path))
      W.work.changed = W.work.changed.filter((x) => f && !f.has(x.path))
      W.refs.stashes.unshift({ id: id(99), message: 'On main: x', at: now, new: null })
    },
    unstash: (a) => {
      if (a.pop) W.refs.stashes = W.refs.stashes.filter((s) => s.id !== a.id)
    },
    'drop-stash': (a) => {
      const s = W.refs.stashes.find((s) => s.id === a.id)
      W.refs.stashes = W.refs.stashes.filter((x) => x !== s)
      return { act: 'keep-stash', id: a.id, message: s.message }
    },
    'keep-stash': (a) => W.refs.stashes.unshift({ id: a.id, message: a.message, at: now, new: null }),
    switch: (a) => {
      W.work.branch = a.name
    },
    branch: (a) => {
      W.refs.branches.push({ name: a.name, id: id(1), upstream: '', ahead: 0, behind: 0, gone: false, at: now, subject: 'x', elsewhere: false })
      if (a.switch) W.work.branch = a.name
    },
    'drop-ref': (a) => {
      const n = a.name.split('/').slice(2).join('/'),
        b = W.refs.branches.find((b) => b.name === n)
      W.refs.branches = W.refs.branches.filter((x) => x !== b)
      W.refs.tags = W.refs.tags.filter((t) => a.name !== 'refs/tags/' + t.name)
      return { act: 'keep-ref', name: a.name, id: id(2), upstream: '' }
    },
    merge: (a) => {
      if (W.clashes) {
        W.work.clash = [it('src/bank/pay.ts', 'UU'), it('README.md', 'DU')]
        W.work.halfway = { what: a.how === 'squash' ? 'squash' : 'merge', ours: W.work.branch, theirs: 'feature/refunds', at: 0, of: 0, abort: true }
        return 'clash'
      }
      return { act: 'rewind', from: id(9), to: id(1) }
    },
    take: (a) => {
      W.work.clash = W.work.clash.filter((x) => x.path !== a.file)
      W.work.staged.push(it(a.file, 'M'))
    },
    settle: (a) => does.take(a),
    continue: () => {
      W.work.halfway = null
      W.work.staged = []
    },
    abort: () => {
      if (W.work.halfway?.what === 'bisect') W.work.branch = 'main'
      W.work.halfway = null
      W.work.clash = []
    },
    'drop-branches': (a) => {
      const was = W.refs.branches
      W.refs.branches = was.filter((b) => !a.names.includes(b.name))
      return { act: 'keep-branches', all: a.names.map((name) => ({ name, id: id(3), upstream: '' })) }
    },
    'keep-branches': () => {},
    pulls: (a) => {
      W.refs.rebases = a.rebase
    },
    tree: (a) => {
      if (!W.refs.trees.length) W.refs.trees = [W.tree('/Users/ann/code/billing-api', 'main', { main: true, here: true })]
      W.refs.trees.push(W.tree(a.path, a.branch))
      if (a.at) W.refs.branches.push({ name: a.branch, id: id(1), upstream: '', ahead: 0, behind: 0, gone: false, at: now, subject: 'x', elsewhere: true })
    },
    only: (a) => {
      const was = W.refs.only
      W.refs.only = a.folders
      return { act: 'only', folders: was }
    },
    'drop-tree': (a) => {
      const t = W.refs.trees.find((t) => t.path === a.path)
      W.refs.trees = W.refs.trees.filter((x) => x !== t)
      return { act: 'tree', path: a.path, branch: t.branch }
    },
    bisect: () => W.hunt('', 11, 4),
    verdict: (a) => {
      const h = W.work.halfway.hunt,
        said = h.said + a.how[0].replace('s', 's'),
        among = Math.ceil(h.among / 2)
      W.hunt(
        said,
        among,
        among < 2 ? 0 : h.left - 1,
        among < 2 ? { id: id(4), subject: 'Round the total to two places, and count every item in the cart', name: 'Bo Chan', email: 'bo@acme.dev' } : null,
      )
    },
    receive: () => ({ act: 'rewind', from: id(9), to: id(1) }),
    return: () => ({ act: 'rewind', from: id(9), to: id(1) }),
    reset: () => ({ act: 'back', id: id(9), kept: null }),
    patch: () => {},
    restore: (a) => {
      W.work.changed = [...W.work.changed.filter((x) => x.path !== a.file), it(a.file, 'M')]
      return { act: 'put', file: a.file, blob: id(7) }
    },
    pick: (a) => ({ act: 'rewind', from: id(9), to: id(1) }),
    put: () => {},
    anyway: (a) => does[a.deed.act]?.(a.deed),
    unchecked: (a) => does[a.deed.act]?.(a.deed),
    rewrite: (a) => {
      const of = Object.fromEntries(W.drafts.map((d) => [d.id, d])),
        rest = W.drafts.filter((d) => !a.steps.some((s) => s.id === d.id)),
        was = structuredClone(W.drafts)
      const next = a.steps
        .filter((s) => s.how === 'keep')
        .map((s) => ({
          ...of[s.id],
          ...(s.message ? { subject: s.message.split('\n')[0], body: s.message.split('\n').slice(2).join('\n') } : {}),
          pushed: false,
          id: s.id.replace(/^c/, 'd'),
        }))
      W.drafts = [...next.reverse(), ...rest]
      const old = W.work.head
      W.work.head = W.drafts[0].id
      W.was = [old, was]
      return { act: 'rewind', from: W.work.head, to: old }
    },
    rewind: (a) => {
      if (a.staged) W.work.staged = W.put
      else [W.work.head, W.drafts] = W.was
    },
    into: () => {
      W.put = W.work.staged
      W.work.staged = []
      return { act: 'rewind', from: id(9), to: id(1), staged: true }
    },
  }
  T.invoke = async (c, a, o) => {
    if (c === 'work') {
      await z(W.slowwork ?? 8)
      return structuredClone(W.work)
    }
    if (c === 'refs') return structuredClone(W.refs)
    if (c === 'locks') {
      if (!W.locks) throw "github.com can't lock files."
      return structuredClone(W.locks)
    }
    if (c === 'lock_file' || c === 'unlock_file') {
      F.calls.push([c, a])
      await z(120)
      const e = W.fail.shift()
      if (e) throw e
      if (c === 'lock_file') W.locks.push({ id: 'L' + a.file, path: a.file, who: 'ann', mine: true })
      else W.locks = W.locks.filter((l) => l.id !== a.id)
      return
    }
    if (c === 'alone') return W.alone ?? 0
    if (c === 'coming') {
      F.calls.push([c, a])
      return structuredClone(W.coming)
    }
    if (c === 'after') return W.after ?? [2, 0]
    if (c === 'edit') {
      F.calls.push([c, a])
      if (W.several && !W.editor) throw '[editor] '
      if (W.editor === 'gone') {
        W.editor = null
        throw "[editor] Can't open Cursor. Choose another editor."
      }
      return
    }
    if (c === 'editors')
      return {
        list: [
          ['VS Code', 'com.microsoft.VSCode'],
          ['Cursor', 'gone'],
          ['Antigravity', 'com.google.antigravity'],
          ['IntelliJ IDEA CE', 'com.jetbrains.intellij.ce'],
          ['Xcode', 'com.apple.dt.Xcode'],
        ].map(([name, app]) => ({ name, app, icon: (window.__icons ?? {})[app] ?? null })),
        now: W.editor ?? null,
      }
    if (c === 'set_editor') {
      F.calls.push([c, a])
      W.editor = a.app
      return
    }
    if (c === 'fetch') {
      F.calls.push([c, a])
      await z(F.net ?? 400)
      for (const p of a.paths) if (W.news?.[p]) F.change[p] = { ...F.change[p], behind: W.news[p] }
      return W.unfetched ?? {}
    }
    if (c === 'about') return ['macOS 26.1, aarch64', 'git version 2.50.1']
    if (c === 'visit') {
      const v = W.visit
      W.visit = null
      return v ?? null
    }
    if (c === 'shim') {
      await z(120)
      return { ...W.shim }
    }
    if (c === 'set_shim') {
      F.calls.push([c, a])
      await z(120)
      const e = W.fail.shift()
      if (e) throw e
      return (W.shim = a.on ? { file: '/Users/ann/.local/bin/pushas', fixed: false, line: W.line ?? null } : { file: null, fixed: false, line: null })
    }
    if (c === 'save_accounts') {
      F.calls.push([c, a])
      return
    }
    if (c === 'read_accounts') {
      F.calls.push([c, a])
      const e = W.fail.shift()
      if (e) throw e
      return structuredClone(W.offers)
    }
    if (c === 'take_accounts') {
      F.calls.push([c, a])
      await z(100)
      return a.chosen.filter((i) => !W.offers[i].twin).length
    }
    if (c === 'people') {
      await z(20)
      return structuredClone(W.people)
    }
    if (c === 'template') return structuredClone(W.template)
    if (c === 'places') {
      await z(20)
      return structuredClone(W.places)
    }
    if (c === 'patch_name') return 'Add-invoice-export'
    if (c === 'save_patch' || c === 'terminal') {
      F.calls.push([c, a])
      return
    }
    if (c.startsWith('plugin:dialog|')) {
      F.calls.push([c, a])
      if (c.endsWith('save')) return W.saveas ?? null
      if (c.endsWith('open') && W.pick) return W.pick
    }
    if (c === 'finished') {
      F.calls.push([c, a])
      return structuredClone(W.finished.filter((f) => !W.none))
    }
    if (c === 'modules') {
      F.calls.push([c, a])
      await z(300)
      for (const m of W.refs.modules) if (!a.only || a.only === m.path) m.state = 'same'
      return
    }
    if (c === 'send' || c === 'unsend') {
      F.calls.push([c, a])
      await z(200)
      return
    }
    if (c === 'diff') {
      await z(10)
      const f = a.of.file
      if (f.endsWith('.mp4')) return { kind: 'lfs', hunks: [], mode: null, parts: false, lfs: [12e6, 14.4e6] }
      if (f.endsWith('.png')) return { kind: 'image', hunks: [], mode: null, parts: false }
      if (a.of.new) return { kind: 'text', mode: null, parts: false, hunks: [{ id: '', old: 0, new: 1, title: '', text: '+export const shop = "ร้านกาแฟ"\n' }] }
      const h = [1, 2, 3].map((n) => ({
        id: f + n,
        old: W.text.old * n,
        new: W.text.new * n,
        title: W.text.title,
        text:
          W.text.text.replaceAll('sum', ['sum', 'all', 'amount'][n - 1]) +
          (n === 3
            ? '+// a line that is much longer than the window is wide, so that you have to scroll to the side to read what is at the end of it, as in many files\n'
            : ''),
      }))
      return { kind: 'text', mode: null, parts: !a.of.commit && !a.of.blind, hunks: h.filter((x) => !W.gone?.includes(x.id)) }
    }
    if (c === 'compare') {
      F.calls.push([c, a])
      await z(60)
      const f = ['src/cart/total.ts', 'src/cart/refund.ts', 'src/pages/checkout/PaymentMethodPicker.svelte', 'docs/prices.md', 'public/logo.png'].slice(
        0,
        a.since ? 3 : 5,
      )
      if (W.nodiff) f.length = 0
      return {
        from: id(5),
        to: id(2),
        files: f.map((path, i) => ({
          path,
          from: i === 1 ? 'src/cart/back.ts' : null,
          added: path.endsWith('png') ? null : 12 * i + 3,
          removed: path.endsWith('png') ? null : i * 4,
        })),
        ahead: a.from === 'HEAD' ? 12 : 3,
        behind: a.from === 'HEAD' ? 3 : 12,
      }
    }
    if (c === 'trail') {
      F.calls.push([c, a])
      await z(W.slowtrail ?? 80)
      const g = await inner('graph', { path: a.path, skip: 0 }, o)
      return g.filter((x, i) => i % 4 === 1).map((x, i) => [x.id, i > 2 ? 'src/old/name.ts' : a.file])
    }
    if (c === 'code') {
      F.calls.push([c, a])
      if (!a.text) return []
      await z(W.slowtrail ?? 80)
      if (W.nocode) return []
      const g = await inner('graph', { path: a.path, skip: 0 }, o)
      return g.filter((x, i) => i % 5 === 2).map((x, i) => ({ id: x.id, file: 'src/cart/total.ts', added: i % 2 ? 0 : 2, removed: i % 2 ? 1 : 0 }))
    }
    if (c === 'unshallow') {
      F.calls.push([c, a])
      await z(200)
      W.refs.short = false
      return
    }
    if (c === 'files') {
      F.calls.push([c, a])
      await z(30)
      const some = ['README.md', 'package.json', 'src/App.svelte', 'src/cart/total.ts', 'src/cart/refund.ts', 'src/cart/types.ts', 'src/pages/checkout/PaymentMethodPicker.svelte', 'src/pages/checkout/Summary.svelte', 'src/lib/ร้าน กาแฟ.ts', 'docs/guides/refunds/how-a-refund-goes-through-the-bank.md', 'docs/prices.md', 'public/logo.png', 'public/film.mp4', 'vendor/ledger/'].sort() // prettier-ignore
      for (let i = 0; i < (W.plenty ?? 0); i++) some.push(`gen/part-${i % 90}/of-${i % 11}/file-${i}.ts`)
      return { id: a.name === 'HEAD' ? W.work.head : id(5), files: some }
    }
    if (c === 'content') {
      F.calls.push([c, a])
      await z(15)
      const f = a.file
      if (f.endsWith('.png')) return { kind: 'image', text: '', size: 9e3 }
      if (f.endsWith('.mp4')) return { kind: 'lfs', text: '', size: 14.4e6 }
      if (f.endsWith('.md')) return { kind: 'text', size: 400, text: `# ${f}\n\nWhat the shop bills, and when.\n\n- Run \`pnpm dev\` to start it.\n- Prices are in the smallest coin.\n` }
      return { kind: 'text', size: 900, text: Array.from({ length: W.long ?? 6 }, (_, i) => `import { round } from '../lib/round'\n\n/** What the customer pays, with every discount taken off. */\nexport function total${i || ''}(cart: Cart) {\n  const sum = cart.items.reduce((sum, item) => sum + item.price * item.count, 0)\n  return round(sum - cart.discount) // ${f}\n}\n`).join('\n') }
    }
    if (c === 'blame') {
      F.calls.push([c, a])
      await z(W.slowblame ?? 15)
      if (a.file.endsWith('.png')) return { kind: 'binary', text: '', sources: [], stretches: [] }
      const base = [
        "import { round } from '../lib/round'",
        "import type { Cart, Item } from './types'",
        '',
        '/** What the customer pays, with every discount taken off. */',
        'export function total(cart: Cart) {',
        '  const sum = cart.items.reduce((sum, item) => sum + item.price * item.count, 0)',
        '  return round(sum - cart.discount)',
        '}',
        '',
        'export const isEmpty = (cart: Cart) => !cart.items.length',
        '',
      ]
      const text = Array.from({ length: W.long ?? 12 }, (_, i) => base.map((l) => l.replace('total', i ? 'total' + i : 'total')).join('\n')).join('\n') + '\n',
        n = text.split('\n').length - 1
      const src = [
        ['', 'Not Committed Yet', 'not.committed.yet', 0, 'x', [id(1), a.file]],
        [id(2), 'Ann Lee', 'ann@acme.dev', now - 9e4, 'Add invoice export', [id(5), a.file]],
        [id(5), 'Bo Chan', 'bo@acme.dev', now - 4e6, 'Round the total to two places, and count every item in the cart', [id(8), 'src/cart/sum.ts']],
        [id(8), 'Cy Moon', 'cy@acme.dev', now - 4e7, 'First version of the cart', null],
      ]
        .slice(a.commit ? 1 + Math.min(2, (W.back = (W.back ?? 0) + 1)) : 0)
        .map(([i, name, email, at, subject, before]) => ({ id: i, name, email, at, subject, before }))
      const st = []
      let k = 0,
        j = 0
      const from = a.commit ? 0 : 1
      while (k < n) {
        const l = Math.min(n - k, [3, 1, 2, 5, 4, 1, 7][j % 7])
        st.push({ source: j === 4 && !a.commit ? 0 : Math.min(src.length - 1, from + ((j * 5) % 3)), lines: l, from: k + 1 })
        k += l
        j++
      }
      return { kind: 'text', text, sources: src, stretches: st }
    }
    if (c === 'picture') {
      const k = document.createElement('canvas')
      k.width = k.height = 120
      const p = k.getContext('2d')
      p.fillStyle = a.after ? '#e8743b' : '#3d6df2'
      p.beginPath()
      p.arc(60, 60, 50, 0, 7)
      p.fill()
      return await (await new Promise((r) => k.toBlob(r))).arrayBuffer()
    }
    if (c === 'drafts') {
      await z(20)
      return structuredClone(W.drafts)
    }
    if (c === 'forced') {
      F.calls.push([c, a])
      await z(W.slow ?? 200)
      return structuredClone(W.forced)
    }
    if (c === 'replace') {
      F.calls.push([c, a])
      await z(200)
      const e = W.fail.shift()
      if (e) throw e
      for (const r of ['billing-api']) W.pushed = true
      return
    }
    if (c === 'clash') return structuredClone(W.clash)
    if (c === 'rules') return { text: W.rules ?? null, usual: '# Can be installed or built again\nnode_modules/\n' }
    if (c === 'try_rules') {
      await z(60)
      const lines = a.text.split('\n').filter((l) => l && !l.startsWith('#'))
      const hit = (p, l) => {
        const [is, line] = [p.replace(/\/$/, ''), l.replace(/^!/, '').replace(/^\/|\/$/g, '').replace(/\\/g, '')]
        return line.startsWith('*') ? is.endsWith(line.slice(1)) : is === line
      }
      const kept = (p) => lines.reduce((now, l) => (hit(p, l) ? !l.startsWith('!') : now), false)
      const few = (list) => ({ list, count: list.length })
      const all = W.loose ?? ['.env', 'build/', 'node_modules/', 'notes [old].txt', 'report.log']
      return { out: few(all.filter(kept)), loose: few(all.filter((p) => !kept(p))), known: (W.inGit ?? ['logs/kept.log']).filter(kept) }
    }
    if (c === 'act') {
      W.acts.push(a.act)
      await z(60)
      const e = W.fail.shift()
      if (e) throw e
      if (a.act.act === 'lines') {
        return { undo: a.act.how === 'discard' ? { act: 'patch', id: id(7) } : null, clash: false }
      }
      if (a.act.act === 'hunks') {
        ;(W.gone ??= []).push(...a.act.ids)
        return { undo: a.act.how === 'discard' ? { act: 'patch', id: id(7) } : null, clash: false }
      }
      const r = does[a.act.act]?.(a.act)
      const left = W.left ?? null
      W.left = null
      return { undo: r && r !== 'clash' ? r : null, clash: r === 'clash', left }
    }
    const r = await inner(c, a, o)
    if (c === 'detail') for (const f of r.files) f.from ??= null
    return r
  }
})()
