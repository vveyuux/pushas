<script lang="ts" module>
  export type Option = { value: string; label: string; note?: string; /** A line above it: here begins another group. */ gap?: boolean; /** It takes something away. */ bad?: boolean }
</script>

<script lang="ts">
  import { onDestroy, tick, type Snippet } from 'svelte'
  import { play } from './sound.svelte'

  let {
    options,
    value,
    label,
    class: style = '',
    disabled = false,
    wide = 190,
    rows = 7.5,
    unseen = false,
    onpick,
    mark,
    children,
  }: {
    options: Option[]
    value: string
    label: string
    class?: string
    disabled?: boolean
    /** How wide the list is at least. */
    wide?: number
    /** How many it shows at once. The half one shows there is more. */
    rows?: number
    /** Only a right click somewhere else opens it. It stays there when what is below it moves by itself. */
    unseen?: boolean
    onpick: (value: string) => void
    mark: Snippet<[Option]>
    children: Snippet
  } = $props()

  const ROW = 38
  const GAP = 11 // the room around a line between two groups
  const id = $props.id()
  const chosen = $derived(options.findIndex((o) => o.value === value))

  /** Where each row begins, and where the last one ends. */
  const tops = $derived(options.reduce((all, o) => [...all.slice(0, -1), all.at(-1)! + (o.gap ? GAP : 0), all.at(-1)! + (o.gap ? GAP : 0) + ROW], [0]))

  let button: HTMLElement
  let list = $state<HTMLElement>()
  let shown = $state(false) // on the page, also while it fades out
  let open = $state(false)
  let active = $state(0)
  let away: ReturnType<typeof setTimeout>
  let from: Element | null = null // what had the focus before a right click

  /** Under the button, or where a right click was. */
  async function show(click?: MouseEvent) {
    clearTimeout(away)
    if (click) from = document.activeElement
    button.focus({ preventScroll: true }) // WebKit doesn't on a click, and without it Escape closes the window behind
    play.tap()
    active = Math.max(0, chosen)
    shown = true
    await tick()
    if (!list) return
    // A popover sits above everything, so no scroll box can cut it off.
    if (!list.matches(':popover-open')) list.showPopover()
    place(list, click ? new DOMRect(click.clientX, click.clientY) : button.getBoundingClientRect())
    void list.offsetHeight // start the transition from the closed look
    open = true
    reveal()
  }

  function hide() {
    if (!open) return
    open = false
    if (from instanceof HTMLElement) from.focus({ preventScroll: true })
    from = null
    away = setTimeout(() => (shown = false), 200)
  }

  function place(list: HTMLElement, at: DOMRect) {
    const gap = at.width ? 8 : 2
    const tall = (options.length > rows ? tops[Math.floor(rows)] + ROW / 2 : tops[options.length]) + 12
    const below = innerHeight - at.bottom - gap - 6
    const up = below < tall && at.top > below
    list.style.minWidth = `${Math.min(innerWidth - 16, Math.max(at.width, options.some((o) => o.note) ? 270 : wide))}px`
    list.style.top = up ? 'auto' : `${at.bottom + gap}px`
    list.style.bottom = up ? `${innerHeight - at.top + gap}px` : 'auto'
    list.style.maxHeight = `${Math.min(tall, up ? at.top - gap - 6 : below)}px`
    list.style.width = ''
    const bar = list.offsetWidth - list.clientWidth // it takes its room from the labels
    if (bar) list.style.width = `${list.offsetWidth + bar}px`
    const left = Math.min(innerWidth - list.offsetWidth - 8, Math.max(8, at.left))
    list.style.left = `${left}px`
    list.style.setProperty('--from', up ? '8px' : '-8px')
    list.style.transformOrigin = `${at.width ? 24 : at.left - left}px ${up ? '100%' : '0'}`
  }

  const reveal = () => list?.children[active + 1]?.scrollIntoView({ block: 'nearest' })

  function move(to: number) {
    active = (to + options.length) % options.length
    play.tick(active % 11)
    reveal()
  }

  function pick(index: number) {
    hide()
    onpick(options[index].value)
  }

  function key(event: KeyboardEvent) {
    if (!open) {
      if (event.key !== 'ArrowDown' && event.key !== 'ArrowUp') return
      event.preventDefault()
      return void show()
    }
    if (event.key === 'Tab') return hide()
    if (event.key === 'Escape') hide()
    else if (event.key === 'ArrowDown') move(active + 1)
    else if (event.key === 'ArrowUp') move(active - 1)
    else if (event.key === 'Home') move(0)
    else if (event.key === 'End') move(options.length - 1)
    else if (event.key === 'Enter' || event.key === ' ') pick(active)
    else if (event.key.length === 1 && !event.metaKey && !event.ctrlKey) {
      const from = active + 1
      const next = options.findIndex((_, i) => options[(from + i) % options.length].label.toLowerCase().startsWith(event.key.toLowerCase()))
      if (next >= 0) move(from + next)
    } else return
    event.preventDefault() // Escape must not reach the dialog behind
  }

  function outside(event: Event) {
    const target = event.target as Node
    if (open && !button.contains(target) && !list?.contains(target)) hide()
  }

  onDestroy(() => clearTimeout(away))
</script>

<svelte:window onpointerdowncapture={outside} onwheelcapture={outside} onscrollcapture={(e) => unseen || outside(e)} onresize={hide} onblur={hide} />

<button
  bind:this={button}
  type="button"
  {disabled}
  tabindex={unseen ? -1 : undefined}
  class={['trigger', style]}
  role="combobox"
  aria-label={label}
  aria-haspopup="listbox"
  aria-controls="{id}-list"
  aria-expanded={open}
  aria-activedescendant={open ? `${id}-${active}` : undefined}
  onclick={(e) => (open ? hide() : show(e.button === 2 ? e : undefined))}
  onkeydown={key}
>
  {@render children()}
</button>

{#if shown}
  <div bind:this={list} class={['list', { open }]} id="{id}-list" role="listbox" aria-label={label} popover="manual" inert={!open}>
    <span class="glow" style:transform="translateY({tops[active]}px)"></span>
    {#each options as option, i (option.value)}
      <!-- The button keeps the focus and handles the keys. -->
      <!-- svelte-ignore a11y_click_events_have_key_events -->
      <div
        id="{id}-{i}"
        class={{ gap: option.gap, bad: option.bad }}
        role="option"
        tabindex="-1"
        aria-selected={i === chosen}
        style:--n={Math.min(i, 8)}
        onpointermove={() => (active = i)}
        onclick={() => pick(i)}
      >
        <span class="mark">{@render mark(option)}</span>
        <span class="label">{option.label}</span>
        {#if option.note}<span class="note">{option.note}</span>{/if}
        {#if i === chosen}<svg class="tick" viewBox="0 0 16 16" width="14" height="14" aria-hidden="true"><path d="M3.500 8.500l3 3 6-7" /></svg>{/if}
      </div>
    {/each}
  </div>
{/if}

<style>
  .trigger:not(:global(.field, .button)) {
    display: block;
    padding: 0;
    border: 0;
    border-radius: 999px;
    background: none;
    text-align: left;
  }

  .list {
    position: fixed;
    inset: auto;
    width: max-content; /* as wide as its longest label. Only a very long name of your own is cut off */
    max-width: min(420px, calc(100vw - 16px));
    margin: 0;
    padding: 6px;
    overflow: hidden auto;
    border: 0;
    border-radius: 16px;
    background: var(--card) var(--sheet);
    color: var(--ink);
    box-shadow: var(--float);
    font-size: 14px;
    font-weight: 400;
    opacity: 0;
    transform: translateY(var(--from)) scale(0.95);
    transition: opacity 180ms var(--ease-out), transform 180ms var(--ease-out);
  }

  .open {
    opacity: 1;
    transform: none;
  }

  /* One highlight slides from row to row. */
  .glow {
    position: absolute;
    top: 6px;
    right: 6px;
    left: 6px;
    height: 38px;
    border-radius: 10px;
    background: var(--well);
    box-shadow: var(--well-shadow);
    transition: transform 160ms var(--ease-out);
  }

  [role='option'] {
    position: relative;
    display: flex;
    align-items: center;
    gap: 11px;
    height: 38px;
    padding: 0 10px;
    opacity: 0;
    transform: translateY(var(--from));
    transition: opacity 180ms var(--ease-out), transform 220ms var(--ease-out);
  }

  .open [role='option'] {
    opacity: 1;
    transform: none;
    transition-delay: calc(var(--n) * 14ms);
  }

  /* A line that is pressed into the plate. */
  .gap {
    margin-top: 11px;
  }

  .gap::before {
    content: '';
    position: absolute;
    inset: -6px 8px auto;
    height: 1px;
    background: var(--rim);
    box-shadow: 0 1px 0 var(--hi);
  }

  .bad {
    color: var(--alert-text);
  }

  .mark {
    display: grid;
    flex-shrink: 0;
    place-items: center;
    width: 18px;
  }

  .label {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  [aria-selected='true'] .label {
    font-weight: 600;
  }

  .note {
    margin-left: auto;
    color: var(--quiet);
    font-size: 13px;
  }

  .tick {
    flex-shrink: 0;
    margin-left: auto;
    fill: none;
    stroke: currentColor;
    stroke-linecap: round;
    stroke-linejoin: round;
    stroke-width: 1.8;
  }

  .note + .tick {
    margin-left: 0;
  }

  @media (prefers-reduced-motion: reduce) {
    .list,
    [role='option'] {
      transform: none;
    }

    .glow {
      transition: none;
    }
  }
</style>
