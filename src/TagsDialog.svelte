<script lang="ts">
  import { untrack } from 'svelte'
  import { flip } from 'svelte/animate'
  import { cubicOut } from 'svelte/easing'
  import { prefersReducedMotion } from 'svelte/motion'
  import { crossfade } from 'svelte/transition'
  import Above from './Above.svelte'
  import type { Repo } from './api'
  import Beam from './Beam.svelte'
  import { carry, placeAt } from './carry'
  import { tagHues } from './color'
  import { t } from './i18n.svelte'
  import Key from './Key.svelte'
  import { bar, leave, pop, room, show } from './leave'
  import Letter from './Letter.svelte'
  import Paints from './Paints.svelte'
  import { play } from './sound.svelte'
  import Sticker from './Sticker.svelte'
  import Stroke from './Stroke.svelte'
  import { MOST, same } from './tags'

  /** The tags of one repo: those that are on burn on the screen, the others wait under it. Press one and it goes over. */
  let {
    repo,
    color,
    names,
    colors,
    fresh,
    onset,
    onclose,
  }: { repo: Repo; color: string; /** All tags there are. */ names: string[]; colors: Record<string, string>; /** The color of the next one. */ fresh: string; onset: (tags: string[], colors?: Record<string, string>) => void; onclose: () => void } = $props()

  let on = $derived(repo.tags) // also while you drag one: it moves along, so it is where it will be before you let go
  let words = $state('')
  let paint = $state(untrack(() => fresh))
  let carried = $state<string>()
  let last = $state<string>() // you carried it, so you see it, whatever you look for
  let tall = $state(0)
  let input: HTMLInputElement
  let form: HTMLElement
  let dialog: HTMLElement
  const typed = $derived(words.trim())
  const found = (name: string) => name.toLowerCase().includes(typed.toLowerCase())
  const has = (name: string) => on.some((tag) => same(tag, name))
  const off = $derived(names.filter((name) => !has(name)))
  const listed = $derived(off.filter((name) => found(name) || name === last))
  const there = $derived(names.find((name) => same(name, typed)))

  /** The one in your hand doesn't fly over by itself too. */
  const time = (ms: number) => (carried || prefersReducedMotion.current ? 0 : ms)
  const [send, receive] = crossfade({
    duration: (far) => time(Math.min(300, 170 + far * 0.4)),
    easing: cubicOut,
    // Not from the other side: one that is new, or that you look for.
    fallback: (node) => ({ ...pop(node as HTMLElement), duration: time(180) }),
  })
  const glide = { get duration() { return prefersReducedMotion.current ? 0 : 200 }, easing: cubicOut }

  function turn(name: string, to = !has(name)) {
    play.lamp(to)
    onset(to ? [...on, name] : on.filter((tag) => !same(tag, name)), to && !colors[name] ? { [name]: paint } : {})
  }
  /** Enter takes the first one it found, so nobody makes `desi` beside `design`. */
  function take(event?: Event) {
    event?.preventDefault()
    if (!typed) return
    const name = there ?? (event?.type === 'keydown' ? listed[0] : undefined) ?? typed
    if (!has(name)) turn(name, true)
    words = ''
    paint = untrack(() => fresh)
    input.focus()
  }

  const inside = (box: HTMLElement, x: number, y: number) => {
    const { left, right, top, bottom } = box.getBoundingClientRect()
    return x > left && x < right && y > top && y < bottom
  }
  const pegs = () => [...dialog.querySelectorAll<HTMLElement>('.on .peg:not([inert])')]
  function grab(event: PointerEvent, name: string) {
    const before = on
    carry(event, (event.currentTarget as HTMLElement).querySelector<HTMLElement>('.sticker')!, {
      lift: () => (carried = last = name),
      move(x, y) {
        // It is always on one side or the other: the one it is nearer to.
        const { top, height } = form.getBoundingClientRect()
        const from = on.indexOf(name)
        if (y > top + height / 2) {
          if (from >= 0) (on = on.toSpliced(from, 1)), play.tick(2)
        } else if (from < 0) (on = [...on, name]), play.tick(6)
        else {
          const to = placeAt(pegs(), from, x, y)
          if (to !== from) (on = on.toSpliced(from, 1).toSpliced(to, 0, name)), play.tick(to % 11)
        }
      },
      drop: (put) => put || (on = before),
      place: () => dialog.querySelector<HTMLElement>('.sticker.hollow'),
      end() {
        carried = undefined
        if (has(name) !== before.includes(name)) play.lamp(has(name))
        else if (on.join('\n') !== before.join('\n')) play.slide()
        else return
        onset(on)
      },
    })
  }
  /** With the keyboard: Alt and an arrow. */
  function step(event: KeyboardEvent, name: string) {
    const by = { ArrowLeft: -1, ArrowUp: -1, ArrowRight: 1, ArrowDown: 1 }[event.key]
    const at = on.indexOf(name)
    if (!by || !event.altKey || !on[at + by]) return
    event.preventDefault()
    play.tick((at + by) % 11)
    onset(on.toSpliced(at, 1).toSpliced(at + by, 0, name))
  }
  /** A press beside the window shuts it. */
  function beside(event: PointerEvent) {
    if (event.target === dialog && !inside(dialog, event.clientX, event.clientY)) play.tap(), onclose()
  }
</script>

<dialog bind:this={dialog} {@attach show} out:leave|global {onclose} oncancel={(e) => (e.preventDefault(), onclose())} onpointerdown={beside} aria-labelledby="tags-title">
  <div class="panel screen">
    {#if carried && has(carried)}<Beam color={colors[carried]} round={14} />{/if}
    <span class="letter"><Letter label={repo.name} {color} size={52} /></span>
    <div class="what">
      <h2 id="tags-title">{repo.name}</h2>
      <div class="on fades calm" role="group" aria-label={t('On this repo')} {@attach bar} style:height={tall ? `${tall}px` : null}><div class="pegs" bind:offsetHeight={tall}>
        {#each on as name (name)}
          <!-- svelte-ignore a11y_no_static_element_interactions -->
          <span class={['peg', { dim: typed && !found(name) && name !== last }]} in:receive={{ key: name }} out:send={{ key: name }} animate:flip={glide} onpointerdown={(e) => grab(e, name)} onkeydown={(e) => step(e, name)}>
            <Sticker {name} color={colors[name]} lit hollow={carried === name} onclick={() => turn(name, false)} />
          </span>
        {:else}
          <p>{names.length ? t('No tags yet. Press one, or drag it up here.') : t('No tags yet. Type a name for the first one.')}</p>
        {/each}
      </div></div>
    </div>
    <span class="shut"><Key icon="close" label={t('Close')} tone="plain" small onclick={() => (play.tap(), onclose())} /></span>
  </div>

  <form onsubmit={take} bind:this={form}>
    <span class="lens"><Stroke name="find" size={17} /></span>
    <!-- svelte-ignore a11y_autofocus -->
    <input class="field" autofocus autocomplete="off" autocapitalize="off" spellcheck="false" maxlength={MOST} aria-label={t('Find a tag, or name a new one')} placeholder={t('Find a tag, or name a new one')} bind:value={words} bind:this={input} oninput={() => (last = undefined)} onkeydown={(e) => e.key === 'Enter' && take(e)} />
    {#if typed && !there}<span class="within" transition:pop><button class="button main">{t('Create')}</button></span>{/if}
  </form>
  {#if typed && !there}<div class="paints" transition:room>{#key fresh}<Paints of={tagHues} bind:color={paint} />{/key}</div>{/if}

  <div class="low">
  {#if carried && !has(carried)}<Beam color={colors[carried]} round={14} />{/if}
  <div class="tray fades calm" role="group" aria-label={t('Your other tags')} {@attach bar}><div class="pegs">
    {#each listed as name (name)}
      <!-- svelte-ignore a11y_no_static_element_interactions -->
      <span class="peg" in:receive={{ key: name }} out:send={{ key: name }} animate:flip={glide} onpointerdown={(e) => grab(e, name)}>
        <Sticker {name} color={colors[name]} hollow={carried === name} onclick={() => turn(name, true)} />
      </span>
    {:else}
      <p>
        {#if typed && there && has(there)}{t('{name} is on already.', { name: there })}
        {:else if typed}{t('Press Enter to create {name}.', { name: typed })}
        {:else if names.length}{t('All of them are on.')}
        {:else}{t('Tags put repos together: a client, a team, or what you do later. Only PushAs knows them, git does not.')}{/if}
      </p>
    {/each}
  </div></div>
  </div>
  <Above />
</dialog>

<style>
  /* Nothing in it needs the window to scroll, and the knob may reach over its edge. */
  dialog {
    width: min(540px, calc(100vw - 24px));
    max-height: none;
    padding: 12px;
    overflow: visible;
  }

  .panel {
    position: relative;
    z-index: 1; /* what flies up from the tray goes over what is between */
    display: flex;
    gap: 18px;
    min-height: 116px;
    padding: 18px 16px 14px 20px;
    border-radius: 14px;
  }

  .letter {
    flex-shrink: 0;
    padding-top: 3px;
  }

  .what {
    flex: 1;
    min-width: 0;
  }

  h2 {
    margin-right: 34px;
    overflow: hidden;
    font-size: 20px;
    line-height: 28px;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .shut {
    position: absolute;
    top: 8px;
    right: 8px;
  }

  .on,
  .tray,
  .low {
    position: relative;
  }

  .pegs {
    display: flex;
    flex-wrap: wrap;
    gap: 9px;
    align-content: flex-start;
  }

  /* As wide on every side as the light goes. */
  .on {
    height: 60px;
    max-height: min(196px, 26vh);
    margin: -4px -16px -12px -14px;
    transition: height 240ms var(--ease-out);
  }

  .on .pegs {
    min-height: 60px;
    padding: 14px;
  }

  .low {
    margin-top: 8px;
  }

  .tray {
    height: min(226px, calc(100vh - 330px));
    min-height: 74px;
  }

  .tray .pegs {
    padding: 12px 0 14px 10px;
  }

  .peg {
    display: flex;
    max-width: 100%;
    height: 32px;
    transition: opacity 160ms ease;
  }

  .dim {
    opacity: 0.3;
  }

  p {
    padding-top: 5px;
    color: var(--quiet);
    text-wrap: pretty;
  }

  form {
    position: relative;
    display: flex;
    margin-top: 12px;
  }

  .field {
    flex: 1;
    padding-right: 92px;
    padding-left: 38px;
  }

  .lens {
    position: absolute;
    top: 0;
    bottom: 0;
    left: 12px;
    display: grid;
    place-items: center;
    color: var(--quiet);
    pointer-events: none;
  }

  .paints {
    position: relative;
    z-index: 2; /* the knob opens over the tray */
    padding: 14px 6px 6px;
  }

  @media (prefers-reduced-motion: reduce) {
    .on {
      transition: none;
    }
  }
</style>
