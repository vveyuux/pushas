<script lang="ts">
  import { untrack } from 'svelte'
  import { flip } from 'svelte/animate'
  import { cubicOut } from 'svelte/easing'
  import { prefersReducedMotion } from 'svelte/motion'
  import Above from './Above.svelte'
  import type { Repo } from './api'
  import { carry, fly, placeAt } from './carry'
  import { tagHues } from './color'
  import { repoCount, t } from './i18n.svelte'
  import Key from './Key.svelte'
  import { bar, leave, pop, room, show } from './leave'
  import Maker from './Maker.svelte'
  import Paints from './Paints.svelte'
  import { play } from './sound.svelte'
  import Sticker from './Sticker.svelte'
  import { MOST, same } from './tags'

  /** All your tags. Press one to give it another name or color, drag it to another place, or make a new one. What you do is done at once. */
  let {
    name = '',
    names,
    colors,
    repos,
    fresh,
    onmake,
    onpaint,
    onrename,
    onsort,
    onrepos,
    onremove,
    onclose,
  }: {
    /** The one that is open first. Without one, a new one. */
    name?: string
    names: string[]
    colors: Record<string, string>
    repos: Repo[]
    /** The color of the next one. */
    fresh: string
    onmake: (name: string, color: string) => void
    onpaint: (name: string, color: string) => void
    onrename: (old: string, name: string) => void
    onsort: (names: string[]) => void
    onrepos: (name: string) => void
    onremove: (name: string) => void
    onclose: () => void
  } = $props()

  let picked = $state(untrack(() => name)) // without a name it is the new one
  const chosen = $derived(names.includes(picked) ? picked : '')
  let words = $state(untrack(() => name))
  let paint = $state(untrack(() => fresh)) // of the new one
  let line = $derived(names) // the order while you drag
  let carried = $state<string>()
  let made = $state<Record<string, 'on its way' | 'there'>>({}) // the new ones: they burn until they lie in their place, and a moment more
  let turns = $state(0) // each new one leaves the screen for the next
  let input: HTMLInputElement
  let tray: HTMLElement
  let dialog: HTMLElement
  const typed = $derived(words.trim())
  const color = $derived(chosen ? colors[chosen] : paint)
  const count = $derived.by(() => {
    const uses: Record<string, number> = {}
    for (const { tags } of repos) for (const tag of tags) uses[tag] = (uses[tag] ?? 0) + 1
    return uses
  })
  const on = $derived(chosen ? repos.filter((repo) => repo.tags.includes(chosen)).map((repo) => repo.name) : [])
  /** Under a name that is there already, the two become one. */
  const twin = $derived(names.find((tag) => same(tag, typed) && tag !== chosen))
  const changed = $derived(typed !== chosen && !!typed)

  function pick(next: string) {
    if (next !== chosen) play.lamp(true)
    picked = next
    words = next
    if (!next) paint = fresh
    input.focus()
  }
  function done(event?: Event) {
    event?.preventDefault()
    if (!changed) return
    if (chosen) {
      const next = twin ?? typed
      onrename(chosen, next)
      picked = words = next
    } else if (twin) pick(twin)
    else {
      const name = typed
      play.lamp(true)
      made[name] = 'on its way'
      fly(
        dialog.querySelector<HTMLElement>('.maker .sticker')!,
        () => pegs().find((peg) => peg.dataset.name === name)?.querySelector<HTMLElement>('.sticker'),
        () => {
          play.slide()
          made[name] = 'there'
          setTimeout(() => delete made[name], 420)
        },
      )
      onmake(name, paint)
      turns++
      words = ''
      paint = untrack(() => fresh)
      tray.scrollTo({ top: 0, behavior: prefersReducedMotion.current ? 'auto' : 'smooth' })
    }
  }
  function remove(gone: string) {
    const at = names.indexOf(gone)
    if (gone === chosen) (picked = words = names[at + 1] ?? names[at - 1] ?? '')
    onremove(gone)
  }

  const pegs = () => [...tray.querySelectorAll<HTMLElement>('.peg[data-name]:not([inert])')]
  function grab(event: PointerEvent, name: string) {
    const before = line
    carry(event, (event.currentTarget as HTMLElement).querySelector<HTMLElement>('.sticker')!, {
      lift: () => (carried = name),
      move(x, y) {
        const { top, bottom } = tray.getBoundingClientRect()
        tray.scrollTop += (Math.max(-60, Math.min(0, y - top - 22)) + Math.min(60, Math.max(0, y - bottom + 22))) / 5
        const from = line.indexOf(name)
        const to = placeAt(pegs(), from, x, y)
        if (to === from) return
        play.tick(to % 11)
        line = line.toSpliced(from, 1).toSpliced(to, 0, name)
      },
      drop: (put) => put || (line = before),
      place: () => tray.querySelector<HTMLElement>('.sticker.hollow'),
      end() {
        carried = undefined
        if (line !== before) play.slide(), onsort(line)
      },
    })
  }
  /** With the keyboard: Alt and an arrow, or the key that deletes. */
  function key(event: KeyboardEvent, name: string) {
    if (/^(Delete|Backspace)$/.test(event.key)) return event.preventDefault(), remove(name), input.focus()
    const by = { ArrowLeft: -1, ArrowUp: -1, ArrowRight: 1, ArrowDown: 1 }[event.key]
    const at = names.indexOf(name)
    if (!by || !event.altKey || !names[at + by]) return
    event.preventDefault()
    play.tick((at + by) % 11)
    onsort(names.toSpliced(at, 1).toSpliced(at + by, 0, name))
  }
  /** Escape gives the name back first, then it shuts the window. */
  function escape(event: KeyboardEvent) {
    if (event.key !== 'Escape' || words === chosen) return
    event.preventDefault()
    event.stopPropagation()
    words = chosen
  }
  /** A press beside the window shuts it. */
  function beside({ target, clientX: x, clientY: y }: PointerEvent) {
    const { left, right, top, bottom } = dialog.getBoundingClientRect()
    if (target === dialog && (x < left || x > right || y < top || y > bottom)) play.tap(), onclose()
  }
</script>

<dialog bind:this={dialog} {@attach show} out:leave|global {onclose} oncancel={(e) => (e.preventDefault(), onclose())} onpointerdown={beside} aria-labelledby="all-tags">
  <h2 id="all-tags">{t('Your tags')}</h2>
  <div class="top">
    <Maker turn={`${turns} ${chosen}`} fresh={!chosen} name={typed || chosen || t('New tag')} {color} lit={!!typed} count={chosen ? on.length : names.length} of={chosen ? t('of {repos}', { repos: repoCount(repos.length) }) : t('Tags')}>
      <span class={['who', { short: chosen }]}>{chosen ? on.join(', ') || t('On no repo yet') : t('Press one below to change it, or drag it to another place.')}</span>
    </Maker>
    {#if chosen}
      <span class="acts" transition:pop>
        <button type="button" class="button" onclick={() => onrepos(chosen)}>{t('Choose repos')}</button>
        <Key icon="trash" label={t('Remove tag')} small onclick={() => remove(chosen)} />
      </span>
    {/if}
    <span class="shut"><Key icon="close" label={t('Close')} tone="plain" small onclick={() => (play.tap(), onclose())} /></span>
  </div>

  <form onsubmit={done}>
    <!-- svelte-ignore a11y_autofocus -->
    <input class="field" autofocus autocomplete="off" autocapitalize="off" spellcheck="false" maxlength={MOST} aria-label={t('Name')} placeholder={t('Name, as client or team')} bind:value={words} bind:this={input} onkeydown={escape} />
    {#if changed || !chosen}<span class="within" transition:pop><button class="button main" disabled={!changed}>{chosen ? (twin ? t('Join') : t('Rename')) : twin ? t('Edit tag') : t('Add')}</button></span>{/if}
  </form>
  {#if changed && twin}<p class="twin" transition:room>{chosen ? t('There is a tag {name} already. The two become one.', { name: twin }) : t('There is a tag {name} already.', { name: twin })}</p>{/if}
  <div class="paints">{#key chosen || fresh}<Paints of={tagHues} bind:color={() => color, (next) => (chosen ? onpaint(chosen, next) : (paint = next))} />{/key}</div>

  <div class="tray fades calm" role="group" aria-label={t('Your tags')} bind:this={tray} {@attach bar}><div class="pegs">
    <span class="peg"><Sticker name="+ {t('New tag')}" lit={!chosen} onclick={() => pick('')} /></span>
    {#each line as name (name)}
      <!-- svelte-ignore a11y_no_static_element_interactions -->
      <span class="peg" data-name={name} transition:pop animate:flip={{ duration: prefersReducedMotion.current ? 0 : 200, easing: cubicOut }} onpointerdown={(e) => grab(e, name)} onkeydown={(e) => key(e, name)}>
        <Sticker {name} color={colors[name]} count={count[name] ?? 0} lit={chosen === name || name in made} hollow={carried === name || made[name] === 'on its way'} onclick={() => pick(name)} />
      </span>
    {/each}
  </div></div>
  <Above />
</dialog>

<style>
  dialog {
    width: min(580px, calc(100vw - 24px));
    max-height: none;
    padding: 12px;
    overflow: visible; /* the knob may reach over its edge */
  }

  /* The screen says it. */
  h2 {
    position: absolute;
    opacity: 0;
    pointer-events: none;
  }

  .top {
    position: relative;
  }

  .top :global(.side) {
    margin-right: 26px;
  }

  .shut,
  .acts {
    position: absolute;
    right: 8px;
    color-scheme: dark; /* they lie on the screen */
  }

  .shut {
    top: 8px;
  }

  /* What there is to do with the tag on the screen, beside its repos. */
  .acts {
    right: 14px;
    bottom: 11px;
    display: flex;
    gap: 6px;
    align-items: center;
  }

  .acts .button {
    height: 26px;
    min-height: 0;
    padding: 0 11px;
    border-radius: 9px;
    font-size: 12.5px;
  }

  .short {
    margin-right: 142px;
  }

  .who {
    grid-column: 1 / -1;
    padding-left: 26px;
    overflow: hidden;
    color: var(--quiet);
    font-size: 13px;
    line-height: 18px;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  form {
    position: relative;
    display: flex;
    margin-top: 12px;
  }

  .field {
    flex: 1;
    min-width: 0;
    padding-right: 104px;
  }

  .twin {
    padding: 8px 6px 0;
    color: var(--quiet);
  }

  .paints {
    position: relative;
    z-index: 2; /* the knob opens over the tray */
    padding: 14px 6px 6px;
  }

  .tray {
    position: relative;
    height: min(238px, calc(100vh - 372px));
    min-height: 74px;
    margin-top: 6px;
  }

  .pegs {
    display: flex;
    flex-wrap: wrap;
    gap: 9px 0;
    align-content: flex-start;
    padding: 14px 0 16px 12px;
  }

  .peg {
    display: flex;
    max-width: 100%;
    height: 32px;
    margin-right: 9px;
  }
</style>
