// Signatures. `G` says who signs, and what the host answers.

;(() => {
  const T = window.__TAURI_INTERNALS__,
    inner = T.invoke,
    F = window.__F,
    G = (window.__G = { on: {}, with: {}, gpg: [], foreign: null, fail: '', keys: [], pushes: [], asked: 0, slow: 60 })
  window.fetch = async (u) => {
    G.asked++
    await new Promise((r) => setTimeout(r, 120))
    if (G.down) throw new TypeError('x')
    return { ok: true, json: async () => (/\/keys\?/.test(u) ? G.pushes : G.keys) }
  }
  T.invoke = async (c, a, o) => {
    if (c === 'set_sign') {
      F.calls.push([c, a])
      await new Promise((r) => setTimeout(r, G.slow))
      if (a.on && G.fail) throw G.fail
      G.on[a.id] = a.on
      G.with[a.id] = a.gpg
      return
    }
    if (c === 'gpg_keys') return G.gpg
    if (c === 'gpg_public') return '-----BEGIN PGP PUBLIC KEY BLOCK-----\n' + a.id
    if (c === 'signed') {
      await new Promise((r) => setTimeout(r, G.late ?? 20))
      return G.by ? G.by(a.id) : null
    }
    const r = await inner(c, a, o)
    if (c === 'load') {
      for (const x of r.accounts) {
        x.sign = !!G.on[x.id]
        x.gpg = G.with[x.id] ?? null
        x.public_key ??= 'ssh-ed25519 AAAA' + x.id + ' x@y'
      }
      for (const x of r.repos) x.signer = G.on[x.account] ? x.account : x.account === G.foreign?.[0] ? G.foreign[1] : null
    }
    return r
  }
})()
