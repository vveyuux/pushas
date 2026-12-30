<script lang="ts">
  import { tick, untrack } from 'svelte'
  import { slide } from 'svelte/transition'
  import { api, type Deed, type Tried } from './api'
  import { answer, fileCount, t } from './i18n.svelte'
  import { smooth } from './leave'
  import Letter from './Letter.svelte'
  import Sheet from './Sheet.svelte'
  import { play } from './sound.svelte'
  import Stroke from './Stroke.svelte'

  /** The .gitignore of a repo: a light for everything git doesn't have yet, and the lines themselves. Git says what they mean. */
  let { path, filled = false, onsave, onclose }: { path: string; /** Begins with the usual lines when there is no such file. */ filled?: boolean; /** False when it didn't work and something else says so. */ onsave: (deed: Deed) => Promise<boolean>; onclose: () => void } = $props()

  const LIGHTS = 32
  const SEEN = 8 // rows there is room for
  let most = $state(SEEN) // the others come when the window stands still
  $effect(() => {
    const timer = setTimeout(() => (most = Infinity), 450)
    return () => clearTimeout(timer)
  })
  let seen: string | null = null
  let usual = $state('')
  let ready = $state(false)
  let text = $state('')
  let before = $state('')
  let tried = $state.raw<Tried>()
  let untracks = $state(false)
  let busy = $state(false)
  let error = $state('')
  let area: HTMLTextAreaElement

  untrack(() =>
    api.rules(path).then(
      (rules) => {
        seen = rules.text
        usual = rules.usual
        before = seen ?? ''
        text = seen ?? (filled ? usual : '')
        ready = true
      },
      (e) => (error = answer(String(e))),
    ),
  )

  const items = $derived.by(() => {
    const all = new Map(tried?.loose.list.map((name) => [name, false]))
    for (const name of tried?.out.list ?? []) all.set(name, true)
    return [...all].map(([name, out]) => ({ name, out })).sort((a, b) => (a.name.toLowerCase() < b.name.toLowerCase() ? -1 : 1))
  })
  const total = $derived(tried ? tried.out.count + tried.loose.count : 0)
  const known = $derived(tried?.known ?? [])

  /** The line that means this path and nothing else, as `begin::rule` writes it. */
  const rule = (name: string) => `/${name.replace(/[\\*?[ ]/g, '\\$&')}`
  let wanted: { name: string; out: boolean } | undefined
  let pressed = false // what a press changes shows at once, what you type when you stop
  let turn = 0

  $effect(() => {
    if (!ready) return
    const now = text
    const mine = ++turn
    const timer = setTimeout(async () => {
      try {
        const next = await api.tryRules(path, now)
        if (mine !== turn) return
        tried = next
        error = ''
        const want = wanted
        wanted = undefined
        // Its own line is gone, but another one still says the same.
        if (want && items.find((it) => it.name === want.name)?.out === !want.out) add(want)
      } catch (e) {
        if (mine === turn) error = answer(String(e))
      }
    }, pressed || !untrack(() => tried) ? 0 : 250)
    pressed = false
    return () => clearTimeout(timer)
  })

  function add({ name, out }: { name: string; out: boolean }) {
    pressed = true
    text = `${text && !text.endsWith('\n') ? `${text}\n` : text}${out ? '' : '!'}${rule(name)}\n`
    tick().then(() => (area.scrollTop = area.scrollHeight))
  }

  function toggle(name: string, out: boolean) {
    play.file(out)
    const { list, count } = tried!.out
    const { loose } = tried!
    tried = out
      ? { ...tried!, out: { list: [...list, name], count: count + 1 }, loose: { list: loose.list.filter((it) => it !== name), count: loose.count - 1 } }
      : { ...tried!, out: { list: list.filter((it) => it !== name), count: count - 1 }, loose: { list: [...loose.list, name], count: loose.count + 1 } }
    const lines = text.split('\n')
    const rest = lines.filter((line) => line.trimEnd() !== `${out ? '!' : ''}${rule(name)}`)
    if (rest.length === lines.length) return add({ name, out })
    wanted = { name, out }
    pressed = true
    text = rest.join('\n')
  }

  async function save() {
    if (busy || !ready) return
    busy = true
    error = ''
    try {
      if (await onsave({ act: 'rules', text, seen, out: untracks ? known : [], back: [] })) return onclose()
    } catch (e) {
      error = answer(String(e))
      play.fail()
    }
    busy = false
  }
</script>

<Sheet step="rules" {error} {busy} onsubmit={save} {onclose}>
  {#snippet screen()}
    <div class="gauge screen" aria-hidden="true">
      <span class="digits">{#each (tried?.out.count ?? 0).toLocaleString('en') as digit, i (i)}<Letter label={digit} color="var(--lamp)" size={30} />{/each}</span>
      <span class="of">{t('stay out of git')}</span>
      <span class="lights">{#each { length: LIGHTS }, i (i)}<i class={{ on: total && i < Math.ceil((tried!.out.count / total) * LIGHTS) }}></i>{/each}</span>
    </div>
  {/snippet}

  <h2 id="sheet-title">{t('What stays out of git')}</h2>
  <p>{t("What has a light stays out. This list has what isn't in git yet, and everyone with this repo gets the same .gitignore.")}</p>
  <ul class="picks">
    {#each items.slice(0, most) as { name, out }, n (name)}
      <li class={{ comes: n < SEEN }} style:--n={n}>
        <label title={name}>
          <input type="checkbox" checked={out} onchange={(e) => toggle(name, e.currentTarget.checked)} />
          <Stroke name={name.endsWith('/') ? 'folder' : 'file'} size={18} />
          <strong>{name}</strong>
        </label>
      </li>
    {:else}
      {#if tried}<li class="none">{t('Everything here is in git already.')}</li>{/if}
    {/each}
    {#if total > items.length}<li class="none">{t('{n} more', { n: (total - items.length).toLocaleString('en') })}</li>{/if}
  </ul>
  <label class="lines">
    <strong>{t('Or write the lines yourself')}</strong>
    <textarea class="field" bind:this={area} bind:value={text} rows="6" disabled={!ready} placeholder={'node_modules/\n*.log'} aria-label=".gitignore" wrap="off" autocapitalize="off" autocomplete="off" spellcheck="false"></textarea>
  </label>
  {#if known.length}
    <div class="row" transition:slide={smooth}>
      <div class="text" title={known.slice(0, 20).join('\n')}>
        <strong>{t('Take {files} out of git too', { files: fileCount(known.length) })}</strong>
        <span>{t('Git has them already, so these lines alone change nothing. They stay on this computer, but others lose them when they pull.')}</span>
      </div>
      <button type="button" class="toggle" role="switch" aria-checked={untracks} aria-label={t('Take {files} out of git too', { files: fileCount(known.length) })} onclick={() => ((untracks = !untracks), play.flip(untracks))}></button>
    </div>
  {/if}

  {#snippet footer()}
    {#if ready && !text.trim()}<button type="button" class="button usual" onclick={() => (play.tap(), (pressed = true), (text = usual))}>{t('Put in the usual')}</button>{/if}
    <button type="button" class="button" disabled={busy} onclick={() => (play.tap(), onclose())}>{t('Cancel')}</button>
    <button class="button main" disabled={busy || !ready || (text === before && !(untracks && known.length))}>{t('Save')}</button>
  {/snippet}
</Sheet>

<style>
  .picks {
    height: min(192px, calc(100vh - 560px));
  }

  .picks li {
    padding-left: 8px;
  }

  .comes {
    animation: come 260ms var(--ease-out) calc(var(--n) * 22ms) backwards;
  }

  /* A light that goes on or off jumps a little, so you see which. */
  .picks input {
    transition: background-color 140ms ease, box-shadow 140ms ease, opacity 140ms ease, transform 260ms cubic-bezier(0.34, 1.56, 0.64, 1);
  }

  .picks input:active {
    transform: scale(0.7);
  }

  .picks input:checked {
    transform: scale(1.12);
  }

  @keyframes come {
    from {
      opacity: 0;
      transform: translateY(-8px); /* from above: below the last one it would be longer than the box, and a bar would blink */
    }
  }

  @media (prefers-reduced-motion: reduce) {
    .comes {
      animation: none;
    }

    .picks input {
      transition: none;
    }
  }

  .none {
    padding-left: 10px;
    color: var(--quiet);
    font-size: 13px;
  }

  .none:hover {
    background: none;
  }

  .lines {
    display: grid;
    gap: 6px;
    margin-top: 16px;
  }

  .lines strong {
    font-weight: 500;
  }

  textarea {
    height: 132px;
    font: 12.5px/20px ui-monospace, 'SF Mono', 'Cascadia Mono', Menlo, Consolas, 'Anuphan', monospace;
    color: inherit;
    resize: none;
    scrollbar-width: thin;
  }

  .usual {
    margin-right: auto;
  }
</style>
