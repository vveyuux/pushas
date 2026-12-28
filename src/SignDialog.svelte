<script lang="ts">
  import { prefersReducedMotion } from 'svelte/motion'
  import Above from './Above.svelte'
  import { api, type Account, type Gpg } from './api'
  import { gpgPage, hostName, keyPage, signing } from './hosts'
  import { answer, t } from './i18n.svelte'
  import { leave, show } from './leave'
  import Picker from './Picker.svelte'
  import Seal from './Seal.svelte'
  import Segments from './Segments.svelte'
  import { play } from './sound.svelte'
  import Stroke from './Stroke.svelte'

  /** Has git sign every commit of an account, and helps its host to trust that. `other` is the account whose key git signs them with now. */
  let { account, other, onchange, onopen, onclose }: { account: Account; other?: string; onchange: () => Promise<unknown>; onopen: (url: string) => void; onclose: () => void } = $props()

  // svelte-ignore state_referenced_locally
  let gpg = $state(account.gpg ?? '') // the GPG key it signs with, empty for the one it pushes with
  let keys = $state.raw<Gpg[]>([])
  let half = '' // the public one of `gpg`. A page may only copy right after a click, so it is there before
  let looking = $state(false)

  const host = $derived(hostName(account.host))
  const way = $derived(signing(account.host, account.runs))
  const needs = $derived(gpg && way !== 'none' ? 'gpg' : way)
  const badge = $derived(way === 'twice' || way === 'same') // the others show it in another way, or not at all

  const fits = (key: Gpg) => key.who.some((who) => who.toLowerCase().includes(`<${account.email.toLowerCase()}>`))
  const used = $derived(keys.find((key) => key.id === gpg))
  const odd = $derived(needs === 'gpg' && used && !fits(used) ? t("{email} isn't in this GPG key, so {host} won't trust it for these commits. Choose a key with that email, or add it to this one.", { email: account.email, host }) : '')

  $effect(() => {
    half = ''
    if (gpg) api.gpgPublic(gpg).then((said) => (half = said), () => {})
  })
  // svelte-ignore state_referenced_locally
  if (account.gpg) api.gpgKeys().then((all) => (keys = all), () => {})

  // Which keys a host knows for signatures. Another key starts from the beginning by itself.
  const body = $derived(gpg || (account.public_key?.split(/\s+/).slice(0, 2).join(' ') ?? ''))
  const kept = () => (localStorage.getItem('signing') ?? '').split('\n').filter(Boolean)
  let known = $state(kept())
  const trusted = $derived(needs === 'same' || needs === 'none' || known.includes(`${account.host} ${body}`))

  let scene: HTMLElement
  let stamp: HTMLElement
  let wax: HTMLElement
  let paper: HTMLElement
  // svelte-ignore state_referenced_locally
  let on = $state(!!account.sign)
  // svelte-ignore state_referenced_locally
  let seal = $state<'none' | 'raw' | 'set'>(account.sign ? 'set' : 'none')
  let tilted = $state(false)
  let error = $state('')
  let nokey = $state(false) // GPG was chosen, but there is none on this computer. It still signs with the key it had
  let trouble = $state<'missing' | 'pushes' | 'away' | ''>('')
  let step = $state<'copy' | 'check' | 'busy'>('copy')
  let waiting = $state(false) // GnuPG takes long, so it asks for a passphrase
  const view = $derived(waiting ? 'wait' : nokey ? 'nokey' : error ? 'error' : !on ? 'off' : trusted ? 'done' : 'host')

  const asks = $derived(
    needs === 'gpg'
      ? {
          copy: odd || t('One thing left: {host} has to know this GPG key. Only its public half goes there.', { host }),
          check: t('On {host}, paste the key and save it. Then come back here.', { host }),
          missing: t("{host} doesn't have this GPG key yet. Add it, then check again.", { host }),
          away: answer(`Can't reach ${host}. Check your connection, then try again.`),
        }
      : needs === 'proof'
      ? { copy: t('One thing left: {host} wants to see once that this key is yours. Press Verify next to it on the page with your keys, and do what it says there.', { host }) }
      : {
          copy: t('One thing left: {host} has to know this key as a Signing Key too. That is a second time, even when you push with it already.', { host }),
          check: t('On {host}, choose Signing Key as the Key type, paste the key and press Add SSH key. Then come back here.', { host }),
          missing: t("{host} doesn't have this key as a Signing Key yet. Choose that Key type when you add it, then check again.", { host }),
          pushes: t("{host} has this key only as an Authentication Key, the kind for pushing. Add the same key once more, with Signing Key as the Key type.", { host }),
          away: answer(`Can't reach ${host}. Check your connection, then try again.`),
        },
  )
  const asking = $derived(needs === 'proof' ? 'copy' : trouble || (step === 'copy' ? 'copy' : 'check'))

  let run = 0 // another press ends the show of the one before
  let queue: Promise<unknown> = Promise.resolve() // so the last press is also the last one git hears about
  const name = (key: Gpg) => key.who.find((who) => who.includes(account.email)) ?? key.who[0] ?? key.id.slice(-16)
  const wait = (ms: number) => new Promise((done) => setTimeout(done, ms))
  const out = 'cubic-bezier(0.23, 1, 0.32, 1)'
  const over = 'cubic-bezier(0.77, 0, 0.175, 1)'

  /** The stamp comes down on the paper. What stays there is what git said about the key. */
  async function press(mine: number, tried: Promise<string>) {
    if (prefersReducedMotion.current) {
      const good = !(await tried)
      if (mine !== run) return
      seal = good ? 'set' : 'none'
      if (good) play.stamp()
      return
    }
    tilted = true
    await wait(270)
    if (mine !== run) return
    seal = 'raw' // hot wax lands first
    wax.animate({ transform: ['scale(0.5)', 'scale(1.08)', 'scale(1)'], opacity: [0, 1, 1] }, { duration: 260, easing: out })
    const from = scene.getBoundingClientRect()
    const spot = wax.getBoundingClientRect()
    stamp.style.left = `${spot.left + spot.width / 2 - from.left}px`
    stamp.style.top = `${spot.top + spot.height * 0.7 - from.top}px`
    const down = stamp.animate([{ transform: 'translate(-50%, -100%) translateY(-120px) rotate(-7deg)', opacity: 0, easing: out }, { transform: 'translate(-50%, -100%) translateY(-62px) rotate(-4deg)', opacity: 1, offset: 0.68, easing: 'cubic-bezier(0.55, 0, 1, 0.45)' }, { transform: 'translate(-50%, -100%)', opacity: 1 }], { duration: 430, fill: 'forwards' })
    const [said] = await Promise.all([tried, down.finished.catch(() => {})])
    if (mine !== run) return
    play.stamp()
    paper.animate({ translate: ['0 0', '0 5px', '0 -1px', '0 0'] }, { duration: 260, easing: out })
    stamp.animate({ scale: ['1 1', '1.05 0.93', '1 1'] }, { duration: 200, easing: out })
    if (!said) seal = 'set'
    await wait(190)
    if (mine !== run) return
    stamp.animate([{ transform: 'translate(-50%, -100%)', opacity: 1 }, { transform: 'translate(-50%, -100%) translateY(-130px) rotate(6deg)', opacity: 0 }], { duration: 340, easing: over, fill: 'forwards' })
    if (said) {
      seal = 'none'
      paper.animate({ rotate: ['0deg', '-1.4deg', '1.1deg', '-0.5deg', '0deg'] }, { duration: 320 })
    }
    await wait(150)
    if (mine === run) tilted = false
  }

  function flip() {
    play.flip(!on)
    void set(!on)
  }

  /** Another key signs from now on. Without one it goes back to the key there was. */
  async function choose(kind: 'ssh' | 'gpg') {
    let next = ''
    if (kind === 'gpg') {
      looking = true
      keys = await api.gpgKeys().catch(() => [])
      looking = false
      next = (keys.find((key) => key.id === account.gpg) ?? keys.find(fits) ?? keys[0])?.id ?? ''
      if (!next) {
        nokey = true
        return play.fail()
      }
    }
    nokey = false
    use(next)
  }

  function use(key: string) {
    if (key === gpg) return
    gpg = key
    error = trouble = ''
    step = 'copy'
    if (!on) return
    seal = 'none'
    void set(true)
  }

  async function set(next: boolean) {
    const mine = ++run
    const key = gpg
    on = next
    nokey = false
    error = trouble = ''
    step = 'copy'
    const tried = queue.then(() => api.setSign(account.id, next, key)).then(() => '', (e) => String(e))
    queue = tried
    const slow = setTimeout(() => (waiting = mine === run && next && !!key), 900)
    void tried.then(() => (clearTimeout(slow), mine === run && (waiting = false)))
    if (next) await press(mine, tried)
    else {
      tilted = false
      seal = 'none'
      stamp.getAnimations().forEach((a) => a.cancel())
    }
    const said = await tried
    await onchange()
    if (!said || mine !== run) return
    on = !!account.sign
    if (on) gpg = account.gpg ?? '' // it still signs with the one before
    seal = on ? 'set' : 'none'
    error = answer(said)
    play.fail()
  }

  const trust = () => {
    known = [...known, `${account.host} ${body}`]
    localStorage.setItem('signing', known.join('\n'))
    step = 'copy'
    play.success()
  }

  async function copy() {
    await navigator.clipboard.writeText(gpg ? half : (account.public_key ?? '')).catch(() => {})
    play.tap()
    trouble = ''
    step = 'check'
    onopen((gpg && gpgPage(account.host, account.runs)) || keyPage(account.host, account.runs))
  }

  const theirs = async (kind: string) => {
    const reply = await fetch(`https://api.github.com/users/${encodeURIComponent(account.username!)}/${kind}?per_page=100`, { cache: 'no-store' })
    if (!reply.ok) throw reply.status
    const keys = (await reply.json()) as { key?: string; key_id?: string }[]
    return !!body && keys.some((k) => (gpg ? k.key_id && gpg.endsWith(k.key_id) : k.key?.startsWith(body)))
  }

  /** GitHub tells anyone which keys someone has, so this needs no login. */
  async function check() {
    play.tap()
    if (way !== 'twice' || !account.username) return trust()
    step = 'busy'
    trouble = ''
    try {
      if (await theirs(gpg ? 'gpg_keys' : 'ssh_signing_keys')) return trust()
      trouble = !gpg && (await theirs('keys').catch(() => false)) ? 'pushes' : 'missing'
    } catch {
      trouble = 'away'
    }
    step = 'check'
    play.fail()
  }
</script>

{#snippet verified()}<span class="badge">Verified</span>{/snippet}

<dialog {@attach show} out:leave|global {onclose} oncancel={(e) => (e.preventDefault(), onclose())} aria-labelledby="sign-title" style:--color={account.color}>
  <header>
    <h2 id="sign-title" title={account.label}>{t('Signature of {label}', { label: account.label })}</h2>
    <button class="button" onclick={onclose}>{t('Done')}</button>
  </header>

  <div class="scene" bind:this={scene} aria-hidden="true">
    <div class={['tilt', { tilted }]}>
      <div class="paper" bind:this={paper}>
        <strong>{t('Count every item in the total')}</strong>
        <span class="line">{account.name}</span>
        <span class="line">{account.email}</span>
        <span class="rule"></span>
        <span class="id">commit 4f2a9c1</span>
        <span class="place"></span>
        <span class={['wax', { gone: seal === 'none' }]} bind:this={wax}><Seal label={account.label} color={account.color} size={84} raw={seal === 'raw'} /></span>
      </div>
    </div>
    <div class="stamp" bind:this={stamp} aria-hidden="true">
      <svg viewBox="0 0 120 170" width="106" height="150">
        <defs>
          <linearGradient id="metal"><stop offset="0" stop-color="#8f8f99" /><stop offset=".18" stop-color="#f6f6f9" /><stop offset=".42" stop-color="#b9b9c4" /><stop offset=".62" stop-color="#ececf1" /><stop offset="1" stop-color="#74747e" /></linearGradient>
          <linearGradient id="knob"><stop offset="0" stop-color="#1a1a1d" /><stop offset=".26" stop-color="#77777f" /><stop offset=".44" stop-color="#2f2f34" /><stop offset="1" stop-color="#0c0c0e" /></linearGradient>
          <linearGradient id="fall" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#fff" stop-opacity=".35" /><stop offset=".5" stop-color="#fff" stop-opacity="0" /><stop offset="1" stop-color="#000" stop-opacity=".25" /></linearGradient>
        </defs>
        <path d="M60 4c19 0 29 14 29 31 0 20-15 29-17 50-.5 6 1 13 3 19H45c2-6 3.500-13 3-19-2-21-17-30-17-50C31 18 41 4 60 4z" fill="url(#knob)" />
        <path d="M60 4c19 0 29 14 29 31 0 20-15 29-17 50-.5 6 1 13 3 19H45c2-6 3.500-13 3-19-2-21-17-30-17-50C31 18 41 4 60 4z" fill="url(#fall)" />
        <rect x="42" y="100" width="36" height="9" rx="3" fill={account.color} /><rect x="42" y="100" width="36" height="9" rx="3" fill="url(#fall)" />
        <path d="M45 109h30l4 15H41z" fill="url(#metal)" />
        <path d="M22 130c0-4 3-7 7-7h62c4 0 7 3 7 7v17c0 9-17 15-38 15s-38-6-38-15z" fill="url(#metal)" />
        <path d="M22 145c0 10 17 17 38 17s38-7 38-17c0 7-17 12-38 12s-38-5-38-12z" fill="#000" opacity=".28" />
        <path d="M24 129.500h72" stroke="#fff" stroke-opacity=".7" stroke-width="1.5" />
      </svg>
    </div>
  </div>

  <div class="row">
    <b id="sign-all" title={account.label}>{t('Sign every commit of {label}', { label: account.label })}</b>
    <button class="toggle" role="switch" aria-checked={on} aria-labelledby="sign-all" onclick={flip}></button>
  </div>
  <div class="row with">
    <span>
      <b>{t('Signs with')}</b>
      {#if !gpg}<small>{t('The SSH key it pushes with')}</small>
      {:else if keys.length > 1}
        <Picker options={keys.map((key) => ({ value: key.id, label: name(key), note: key.id.slice(-8) }))} value={gpg} label={t('GPG key')} onpick={use}>
          {#snippet mark()}<Stroke name="key" size={18} />{/snippet}
          <small class="which"><span>{used ? name(used) : gpg.slice(-16)}</span><svg viewBox="0 0 16 16" width="12" height="12" aria-hidden="true"><path d="M4 6l4 4 4-4" /></svg></small>
        </Picker>
      {:else}<small class="which"><span title={gpg}>{used ? name(used) : gpg.slice(-16)}</span></small>{/if}
    </span>
    <Segments label={t('Signs with')} options={[{ name: 'SSH', value: 'ssh' }, { name: 'GPG', value: 'gpg' }]} value={looking || gpg || nokey ? 'gpg' : 'ssh'} onpick={choose} />
  </div>

  <!-- Every message has its place from the start, so the window keeps its size. -->
  <div class="note" aria-live="polite">
    <div class={{ on: view === 'off' }} inert={view !== 'off'}>
      {#if odd}<p class="warn">{odd}</p>
      {:else}<p>{t('Anyone can write your name and email on a commit, but nobody can copy your signature.')} {#if badge}{t('With it on, {host} puts this next to your commits:', { host })} {@render verified()}{/if}</p>{/if}
      {#if other}<p class="warn">{t("Now git signs commits of {label} with the key of {other}. Turn this on, and it uses the key of {label}.", { label: account.label, other })}</p>
      {:else}<p>{t('You can commit and push without it. Only some repos ask for it.')}</p>{/if}
    </div>
    <div class={{ on: view === 'host' }} inert={view !== 'host'}>
      <div class="asks">
        {#each Object.entries(asks) as [ask, text] (ask)}<p class={{ now: ask === asking, warn: ask === trouble || (odd && ask === 'copy') }}>{text}</p>{/each}
      </div>
      <div class="asks">
        <div class={['keys', { now: step === 'copy' }]}>
          <button class="button main" onclick={copy}>{needs === 'proof' ? t('Open {host}', { host }) : t('Copy the key and open {host}', { host })}</button>
          <button class="button" onclick={check}>{t("It's there already")}</button>
        </div>
        <div class={['keys', { now: step !== 'copy' }]}>
          <button class="button main" disabled={step === 'busy'} onclick={check}>{step === 'busy' ? t('Checking…') : needs === 'proof' ? t('I did that') : t('I added it, check now')}</button>
          <button class="button" disabled={step === 'busy'} onclick={copy}>{needs === 'proof' ? t('Open {host}', { host }) : t('Copy again')}</button>
        </div>
      </div>
    </div>
    <div class={{ on: view === 'done' }} inert={view !== 'done'}>
      {#if odd}<p class="warn">{odd}</p>
      {:else if needs === 'none'}<p>{t("New commits of {label} are signed. Not every host shows that, but anyone with your public key can check it.", { label: account.label })}</p>
      {:else}<p>{needs === 'same' ? t('{host} uses the key it has already, so there is nothing else to do.', { host }) : t('{host} knows this key.', { host })} {#if badge}{t('New commits of {label} get this:', { label: account.label })} {@render verified()}{:else}{t('It shows new commits of {label} as signed.', { label: account.label })}{/if}</p>{/if}
      <p>{t('Commits you made before stay as they are.')}</p>
    </div>
    <div class={{ on: view === 'wait' }} inert={view !== 'wait'}><p>{t('GnuPG asks for the passphrase of this key in a window of its own.')}</p></div>
    <div class={{ on: view === 'nokey' }} inert={view !== 'nokey'}>
      <p class="warn">{t('There is no GPG key that can sign on this computer. Make one with GnuPG or bring yours over. You can do without: the SSH key signs just as well.')}</p>
      <div class="keys">
        <button class="button main" onclick={() => (play.tap(), choose('ssh'))}>{t('Use the SSH key')}</button>
        <button class="button" disabled={looking} onclick={() => (play.tap(), choose('gpg'))}>{t('Look again')}</button>
      </div>
    </div>
    <div class={{ on: view === 'error' }} inert={view !== 'error'}>
      <p class="warn">{error}</p>
      <div class="keys"><button class="button" onclick={() => (play.tap(), (error = ''))}>{t('Close')}</button></div>
    </div>
  </div>
  <Above />
</dialog>

<style>
  dialog {
    width: min(500px, calc(100vw - 24px));
    max-height: calc(100vh - 32px);
    overflow: hidden auto;
  }

  header,
  .row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 16px;
  }

  header .button,
  .toggle {
    flex-shrink: 0;
  }

  .row > span,
  .row > b {
    min-width: 0;
  }

  /* As tall with every key. */
  .with {
    min-height: 44px;
    margin-top: 12px;
  }

  .with > span {
    flex: 1;
  }

  .which {
    display: flex;
    gap: 5px;
    align-items: center;
  }

  .which span {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .which svg {
    flex-shrink: 0;
    fill: none;
    stroke: currentColor;
    stroke-linecap: round;
    stroke-linejoin: round;
    stroke-width: 1.8;
  }

  h2,
  b,
  .keys .button {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }


  .scene {
    position: relative;
    display: grid;
    place-items: center;
    height: 268px;
    margin: 16px 0 18px;
    overflow: hidden;
    border-radius: 16px;
    background: radial-gradient(70% 70% at 50% 40%, color-mix(in srgb, var(--color) 13%, transparent), transparent), radial-gradient(circle, light-dark(rgb(34 34 56 / 0.17), rgb(255 255 255 / 0.07)) 1.1px, transparent 1.6px) center / 18px 18px, var(--well);
    box-shadow: var(--well-shadow);
  }

  .tilt {
    transition: transform 420ms cubic-bezier(0.77, 0, 0.175, 1);
    transform: perspective(620px) translateY(0) rotateX(0deg) rotate(-1.5deg) scale(1);
  }

  .tilted {
    transform: perspective(620px) translateY(30px) rotateX(52deg) rotate(0deg) scale(0.94);
    transition-duration: 260ms;
  }

  .paper {
    position: relative;
    display: flex;
    flex-direction: column;
    width: min(344px, 100vw - 104px);
    height: 216px;
    padding: 16px 22px;
    border-radius: 6px;
    background:
      linear-gradient(rgb(255 255 255 / 0.65), transparent 50%),
      light-dark(#f6f4ee, #e6e3da);
    box-shadow: 0 1px 0 rgb(255 255 255 / 0.8) inset, 0 0 0 1px rgb(0 0 0 / 0.12), 0 3px 5px rgb(0 0 0 / 0.16), 0 18px 28px -12px rgb(0 0 0 / 0.42);
    color: #2a2824;
  }

  .paper strong {
    display: -webkit-box;
    flex-shrink: 0;
    margin-bottom: 3px;
    overflow: hidden;
    font-size: 17px;
    font-weight: 600;
    line-height: 27px; /* room for Thai marks, or those of a hidden third line show */
    overflow-wrap: anywhere;
    -webkit-box-orient: vertical;
    -webkit-line-clamp: 2;
    line-clamp: 2;
  }

  .line {
    flex-shrink: 0;
    overflow: hidden;
    color: #6a665c;
    font-size: 13.5px;
    line-height: 19px;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .rule {
    height: 3px;
    margin: 13px 104px 11px 0; /* ends where the wax begins */
    background: radial-gradient(circle, #b9b4a6 1.2px, transparent 1.6px) 0 0 / 9px 3px;
  }

  .id {
    color: #6a665c;
    font-size: 13px;
    font-variant-numeric: tabular-nums;
  }

  /* Where it goes, before there is one. */
  .place {
    position: absolute;
    right: 27px;
    bottom: 19px;
    width: 74px;
    height: 74px;
    border-radius: 50%;
    background: repeating-conic-gradient(#a9a496 0 5deg, transparent 5deg 15deg);
    -webkit-mask: radial-gradient(circle, transparent 34.5px, #000 35px);
    mask: radial-gradient(circle, transparent 34.5px, #000 35px);
  }

  .wax {
    position: absolute;
    right: 22px;
    bottom: 14px;
    rotate: -8deg;
  }

  .wax :global(svg) {
    transition: opacity 180ms var(--ease-out), transform 220ms var(--ease-out);
  }

  .gone :global(svg) {
    opacity: 0;
    transform: translateY(-16px) scale(1.07) rotate(9deg);
  }

  .stamp {
    position: absolute;
    opacity: 0;
    transform: translate(-50%, -100%) translateY(-130px);
    filter: drop-shadow(0 10px 8px rgb(0 0 0 / 0.35));
    pointer-events: none;
  }

  .stamp svg {
    display: block;
  }

  b {
    display: block;
    font-size: 15px;
    font-weight: 500;
  }

  small {
    color: var(--quiet);
    font-size: 13px;
  }

  .note {
    display: grid;
    margin-top: 16px;
    padding-top: 16px;
    border-top: 1px solid var(--line);
  }

  .note > div {
    grid-area: 1 / 1;
    min-height: 92px;
    opacity: 0;
    transform: translateY(6px);
    transition: opacity 120ms ease, transform 0ms 120ms;
  }

  .note > .on {
    opacity: 1;
    transform: none;
    transition: opacity 220ms var(--ease-out) 80ms, transform 220ms var(--ease-out) 80ms;
  }

  .note p {
    color: var(--quiet);
    overflow-wrap: anywhere;
    text-wrap: pretty;
  }

  .note .warn {
    color: var(--alert-text);
  }

  .badge {
    display: inline-block;
    padding: 0 8px;
    border: 1px solid light-dark(#1f883d, #3fb950);
    border-radius: 999px;
    color: light-dark(#1a7f37, #56d364);
    font-size: 12px;
    font-weight: 500;
    line-height: 18px;
    vertical-align: 1px;
  }

  .note p + p {
    margin-top: 6px;
  }

  .asks {
    display: grid;
  }

  .note .asks > * {
    grid-area: 1 / 1;
    visibility: hidden;
  }

  .note .asks p {
    margin: 0;
  }

  .note .asks .now {
    visibility: inherit;
  }

  .keys {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
    margin-top: 12px;
  }

  /* What a host asks takes a line more for one kind of key than for the other. */
  @media (max-width: 520px) {
    .note .asks p {
      min-height: 60px;
    }
  }

  @media (prefers-reduced-motion: reduce) {
    .tilt,
    .gone :global(svg) {
      transition: none;
    }
  }
</style>
