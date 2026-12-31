<script lang="ts">
  import { tick, untrack } from 'svelte'
  import { flip } from 'svelte/animate'
  import { cubicOut } from 'svelte/easing'
  import { prefersReducedMotion } from 'svelte/motion'
  import { carry, placeAt } from './carry'
  import { t } from './i18n.svelte'
  import Key from './Key.svelte'
  import { bar, hold, pop, room } from './leave'
  import { play } from './sound.svelte'
  import Sticker from './Sticker.svelte'

  type Tag = { name: string; count: number }
  /** Your tags in one line over the repos. The rest is in a drawer under it. Drag one to another place, or down to a repo. */
  let {
    tags,
    colors,
    picked,
    onpick,
    onmenu,
    onsort,
    onnew,
    onedit,
    onover,
    ondrop,
  }: {
    /** The one without a name is for the repos that have none. */
    tags: Tag[]
    colors: Record<string, string>
    picked?: string
    onpick: (name: string) => void
    onmenu: (event: MouseEvent, name: string) => void
    onsort: (names: string[]) => void
    onnew: () => void
    onedit: () => void
    /** A tag is carried over this point. Without one it is on the shelf or let go. */
    onover: (name: string, at?: { x: number; y: number }) => void
    /** Let go: whether there is a repo under it that takes it, and then where. */
    ondrop: () => (() => HTMLElement | null) | undefined
  } = $props()

  let line = $derived(tags) // the order while you drag
  let open = $state(false)
  let more = $state(0) // how many are in the drawer
  let tall = $state(0)
  let carried = $state<string>()
  let out = $state(false) // it is in your hand, off the shelf
  let box: HTMLElement
  let clip: HTMLElement
  const pegs = () => [...box.querySelectorAll<HTMLElement>('.peg')].filter((peg) => line.some((tag) => tag.name === peg.dataset.name)) // without one that goes
  const LINE = 41
  const LINES = 4.5 // half a line says that there is more

  /** Shut, only the first line shows. The one that burns always is on it. */
  function measure() {
    const all = pegs()
    if (!all.length) return
    const lit = all.find((peg) => peg.dataset.name === picked)
    if (lit) lit.style.order = ''
    // All are read first: to read one after another was changed lays out all of them again.
    let tops = all.map((peg) => peg.offsetTop)
    if (lit && !open && lit.offsetTop > Math.min(...tops)) {
      lit.style.order = '-1'
      tops = all.map((peg) => peg.offsetTop)
    }
    const top = Math.min(...tops)
    all.forEach((peg, i) => (peg.inert = !open && tops[i] > top))
    more = tops.filter((it) => it > top).length
    tall = Math.min(LINES, new Set(tops).size) * LINE
  }
  $effect(() => {
    void [line, picked, open, colors]
    untrack(measure)
  })
  function sized(node: HTMLElement) {
    const watch = new ResizeObserver(() => requestAnimationFrame(() => carried === undefined && box && measure())) // later, as it changes the height
    watch.observe(node)
    return () => watch.disconnect()
  }

  function pull(on: boolean) {
    play.folder(on)
    open = on
    if (!on) box.scrollTop = 0
    tick().then(() => hold(clip.parentElement!))
  }

  /** The one without a name stays last. */
  const own = () => line.filter((tag) => tag.name)
  function put(from: number, to: number) {
    const next = own()
    next.splice(to, 0, ...next.splice(from, 1))
    line = [...next, ...line.filter((tag) => !tag.name)]
  }
  const sorted = () => onsort(own().map((tag) => tag.name))

  function grab(event: PointerEvent, name: string) {
    if (!name) return
    const lamp = (event.currentTarget as HTMLElement).querySelector<HTMLElement>('.sticker')!
    const before = line
    let repo: ReturnType<typeof ondrop>
    carry(event, lamp, {
      lift: () => (carried = name),
      move(x, y) {
        const { left, right, top, bottom } = clip.getBoundingClientRect()
        const here = x > left - 20 && x < right + 60 && y > top - 30 && y < bottom - 8
        out = !here
        onover(name, here ? undefined : { x, y })
        if (!here) {
          if (line !== before) line = before
          return
        }
        const edge = Math.min(0, y - top - 24) + Math.max(0, y - bottom + 24)
        if (open && edge) box.scrollTop += edge / 4
        const all = pegs().filter((peg) => peg.dataset.name && !peg.inert)
        const from = all.findIndex((peg) => peg.dataset.name === name)
        const to = placeAt(all, from, x, y)
        if (to === from) return
        play.tick(to % 11)
        put(own().findIndex((tag) => tag.name === name), own().findIndex((tag) => tag.name === all[to].dataset.name))
      },
      drop(put) {
        repo = put ? ondrop() : undefined
        if (!put) line = before
      },
      place: () => (repo ? repo() : pegs().find((peg) => peg.dataset.name === name)?.querySelector<HTMLElement>('.sticker')),
      end() {
        if (line !== before) play.slide(), sorted()
        carried = undefined
        out = false
        onover(name)
      },
    })
  }
  /** With the keyboard: Alt and an arrow. */
  function step(event: KeyboardEvent, name: string) {
    const by = { ArrowLeft: -1, ArrowUp: -1, ArrowRight: 1, ArrowDown: 1 }[event.key]
    const at = own().findIndex((tag) => tag.name === name)
    if (!by || !event.altKey || !name || !own()[at + by]) return
    event.preventDefault()
    play.tick((at + by) % 11)
    const button = event.target as HTMLElement
    put(at, at + by)
    sorted()
    tick().then(() => button.focus({ preventScroll: true }))
  }
</script>

<div class={['shelf', { open }]} role="group" aria-label={t('Tags')}>
  <div class="clip" bind:this={clip} style:--tall="{tall}px"><div class="line fades calm" bind:this={box} {@attach bar} {@attach sized}><div class="pegs">
    {#each line as { name, count } (name)}
      <!-- svelte-ignore a11y_no_static_element_interactions -->
      <span class={['peg', { nil: !count && picked !== name, away: out && carried === name && !!name }]} data-name={name} transition:pop onoutroend={measure} animate:flip={{ duration: prefersReducedMotion.current ? 0 : 200, easing: cubicOut }} onpointerdown={(e) => grab(e, name)} onkeydown={(e) => step(e, name)}>
        <Sticker name={name || t('No tag')} color={name ? colors[name] : undefined} {count} lit={picked === name} hollow={!!name && !out && carried === name} onclick={() => onpick(name)} oncontextmenu={(e) => onmenu(e, name)} />
      </span>
    {/each}
  </div></div></div>
  <div class="ends">
    {#if more}
      <button class={['drawer', { open }]} aria-expanded={open} onclick={() => pull(!open)} transition:room={{ axis: 'x' }}>
        <span class="said">{open ? t('Less') : t('{n} more', { n: more })}</span><span class="number">{more}</span>
        <svg viewBox="0 0 16 16" width="14" height="14" aria-hidden="true"><path d="M4 6l4 4 4-4" /></svg>
      </button>
    {/if}
    <Key icon="add" label={t('New tag')} tone="plain" small onclick={onnew} />
    <Key icon="rename" label={t('Your tags')} tone="plain" small onclick={onedit} />
  </div>
</div>

<style>
  .shelf {
    position: relative;
    z-index: 5;
    display: flex;
    flex-shrink: 0;
    align-items: flex-start;
    margin: -4px -4px 0;
  }

  /* The drawer has its whole size also while it is shut, and only this glides. So nothing in it is laid out or drawn again on the way. */
  .clip {
    flex: 1;
    height: 60px;
    min-width: 0;
    margin: -10px 0 0 -4px;
    overflow: hidden;
    -webkit-mask-image: linear-gradient(#000 calc(100% - 8px), transparent);
    mask-image: linear-gradient(#000 calc(100% - 8px), transparent);
    transition: height 300ms var(--ease-out);
  }

  .line,
  .open .clip {
    height: min(calc(var(--tall) + 19px), 34vh);
  }

  .line {
    position: relative;
  }

  .shelf:not(.open) .line {
    padding-right: 14px;
    overflow: hidden;
  }

  /* Wide on every side for the light around them. */
  .pegs {
    display: flex;
    flex-wrap: wrap;
    gap: 9px 0;
    align-content: flex-start;
    padding: 14px 4px 14px 16px;
  }

  .peg {
    display: flex;
    flex-shrink: 0;
    max-width: 100%;
    height: 32px;
    margin-right: 9px;
    will-change: transform; /* each a layer of its own, or the light of one that goes on or off draws all of them again */
    transition: opacity 160ms ease;
  }

  .nil:not(:hover) {
    opacity: 0.5;
  }

  .peg:global([inert]) {
    opacity: 0;
  }

  /* You take a copy of it to a repo, it stays here itself. */
  .away {
    opacity: 0.4;
    animation: stays 200ms ease;
  }

  @keyframes stays {
    from {
      opacity: 0;
    }
  }

  .ends {
    display: flex;
    flex-shrink: 0;
    gap: 3px;
    align-items: center;
    height: 32px;
    margin: 4px 4px 0 6px;
  }

  .drawer {
    display: flex;
    gap: 6px;
    align-items: center;
    height: 30px;
    margin-right: 3px;
    padding: 0 9px 0 11px;
    border: 0;
    border-radius: 9px;
    background: none;
    color: var(--quiet);
    font-size: 13px;
    font-weight: 500;
    white-space: nowrap;
    transition: background-color 140ms ease, box-shadow 140ms ease, color 140ms ease;
  }

  .drawer:hover,
  .drawer.open {
    background: var(--tile) var(--sheen);
    box-shadow: var(--key);
    color: var(--ink);
  }

  .drawer:active {
    box-shadow: var(--pressed);
  }

  .drawer svg {
    fill: none;
    stroke: currentColor;
    stroke-linecap: round;
    stroke-linejoin: round;
    stroke-width: 1.8;
    transition: transform 300ms var(--ease-out);
  }

  .drawer.open svg {
    transform: rotate(180deg);
  }

  .number {
    display: none;
  }

  /* The tags need the room. The plus opens the same window. */
  @media (max-width: 640px) {
    .ends > :last-child,
    .said {
      display: none;
    }

    .number {
      display: inline;
    }
  }

  @media (prefers-reduced-motion: reduce) {
    .clip,
    .drawer svg {
      transition: none;
    }
  }
</style>
