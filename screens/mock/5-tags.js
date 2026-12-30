// Your own tags on the repos.
;(() => {
  const T = window.__TAURI_INTERNALS__,
    inner = T.invoke,
    of = (name) => `/Users/ann/code/${name}`
  const K = (window.__tags = { on: { [of('billing-api')]: ['backend', 'client'], [of('checkout-web')]: ['client'], [of('landing-page')]: ['client'], [of('search-worker')]: ['backend'] }, colors: { backend: 'oklch(0.615 0.190 160)', client: 'oklch(0.660 0.178 350)' }, fail: '' })
  T.invoke = async (c, a) => {
    if (c === 'load') {
      const all = await inner(c, a)
      for (const r of all.repos) r.tags = [...(K.on[r.path] ?? [])]
      all.tag_colors = { ...K.colors }
      return all
    }
    if (c !== 'set_tags') return inner(c, a)
    window.__calls.push([c, a])
    if (K.fail) throw K.fail
    Object.assign(K.on, JSON.parse(JSON.stringify(a.tags)))
    for (const [name, color] of Object.entries(a.colors)) color ? (K.colors[name] = color) : delete K.colors[name]
  }
})()
