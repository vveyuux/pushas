<script lang="ts">
  import { tick, type Snippet } from 'svelte'
  import { prefersReducedMotion } from 'svelte/motion'
  import { backOut, cubicOut } from 'svelte/easing'
  import type { Act } from './api'
  import { t } from './i18n.svelte'

  /** A short message, in the corner or beside what you pressed, with the same seal as the account cards. One that takes its place changes what is on the same plate. */
  let {
    turn,
    text,
    about,
    kind,
    here = false,
    lasts,
    act,
    onclose,
    children,
  }: {
    /** Another one is another message, also when it says the same. */
    turn: string | number
    text: string
    /** Whose answer it is, as there can be a few at the same time. */
    about?: { label: string; color: string }
    kind: 'good' | 'bad' | 'ask' | 'update' | 'busy'
    /** Beside what you pressed. It grows from there, at `--from`. */
    here?: boolean
    /** Milliseconds until it goes. The dots around the seal count them down. */
    lasts?: number
    /** What to do about it. */
    act?: Act
    onclose?: () => void
    children?: Snippet
  } = $props()

  const id = $props.id()
  const marks = { good: 'M3.5 8.5l3 3 6-7', bad: 'M8 3v6M8 12.6v.01', ask: 'M5.7 5.8a2.4 2.4 0 1 1 3.6 2.1c-.8.5-1.3.9-1.3 1.8M8 12.8v.01', update: 'M8 13V3.5M4 7l4-4 4 4', busy: 'M8 13V3.5M4 7l4-4 4 4' }
  /** Solid soon after it left the edge, so nothing shines through it on the way. In and out are the same way, so one that turns around doesn't jump. */
  const css = (t: number) => {
    const [away, small] = prefersReducedMotion.current ? [0, 0] : here ? [0, 0.1] : [22, 0.05]
    return `opacity: ${Math.max(0, Math.min(1, t * 1.7))}; transform: translateY(${(1 - t) * away}px) scale(${1 - small + t * small})`
  }
  const come = (_: HTMLElement) => ({ duration: prefersReducedMotion.current ? 160 : 380, easing: prefersReducedMotion.current ? cubicOut : backOut, css })
  const go = (_: HTMLElement) => ({ duration: 200, easing: cubicOut, css })

  let box = $state<HTMLElement>()
  const GROW = { duration: 360, easing: 'cubic-bezier(0.4, 0.3, 0.15, 1)' }
  // svelte-ignore state_referenced_locally
  let before = turn
  $effect.pre(() => {
    void [text, kind, act?.label]
    const other = turn !== before
    before = turn
    if (box) change(box, other)
  })
  /** The plate grows or shrinks to what comes on it. What was there goes out where it stood, and what is there now starts from the same place. */
  async function change(box: HTMLElement, other: boolean) {
    const [plate, ...parts] = [...box.children].filter((e) => !e.matches('.gone')) as HTMLElement[]
    const was = [box, plate, ...parts].map((e) => e.getBoundingClientRect())
    const names = parts.map((e) => e.classList[0])
    const old = other ? parts.filter((e) => !e.matches('.close')).map((e) => e.cloneNode(true) as HTMLElement) : []
    await tick()
    if (!box.isConnected) return
    const now = box.getBoundingClientRect()
    // It stands still at the corner or beside what you pressed, and everything is measured from there.
    const x = here ? now.left - was[0].left : now.right - was[0].right
    const y = here && !box.parentElement!.style.bottom ? now.top - was[0].top : now.bottom - was[0].bottom
    const from = was.slice(1).map((r) => ({ left: r.left + x, top: r.top + y, right: r.right + x, bottom: r.bottom + y, width: r.width, height: r.height }))
    const still = prefersReducedMotion.current
    const size = from[0]

    for (const e of old) {
      const at = from[names.indexOf(e.classList[0]) + 1]
      e.classList.add('gone')
      e.inert = true
      e.ariaHidden = 'true'
      Object.assign(e.style, { left: `${at.left - now.left}px`, top: `${at.top - now.top}px`, width: `${at.width}px`, height: `${at.height}px` })
      box.append(e)
      if (!still) e.animate({ transform: ['none', `translate(${e.matches('.side') ? 0 : now.left - size.left}px, ${(now.top + now.bottom - size.top - size.bottom) / 2}px)`] }, GROW)
      e.animate({ opacity: [1, 0] }, { duration: e.matches('.seal') ? 180 : 110, easing: 'ease-out', fill: 'forwards' }).finished.then(() => e.remove(), () => e.remove())
    }

    if (!still) plate.animate({ inset: [`${size.top - now.top}px ${now.right - size.right}px ${now.bottom - size.bottom}px ${size.left - now.left}px`, '0px'] }, GROW)
    for (const e of [...box.children] as HTMLElement[]) {
      if (e === plate || e.matches('.gone')) continue
      const at = from[names.indexOf(e.classList[0]) + 1]
      if (e.matches('.seal')) for (const pop of e.getAnimations()) pop.finish() // it is there already
      if (!at || (other && !e.matches('.seal, .close'))) e.animate({ opacity: [0, 1] }, { duration: 200, delay: 70, easing: 'ease-out', fill: 'backwards' })
      if (!at || still) continue
      const to = e.getBoundingClientRect()
      const right = e.matches('.side, .close')
      e.animate({ transform: [`translate(${right ? at.right - to.right : at.left - to.left}px, ${at.top - to.top}px)`, 'none'] }, GROW)
    }
  }
</script>

<div
  bind:this={box}
  class={['toast', kind]}
  style:--color={kind === 'good' ? about?.color : undefined}
  role={kind === 'bad' ? 'alert' : 'status'}
  in:come
  out:go
>
  <i class="plate"></i>
  {#key turn}
    <span class="seal" aria-hidden="true">
      <svg class="orbit" viewBox="0 0 52 52">
        {#if lasts}
          <mask {id}><circle class="left" cx="26" cy="26" r="23.5" pathLength="48" style:animation-duration="{lasts}ms" /></mask>
        {/if}
        <circle class="dots" cx="26" cy="26" r="23.5" pathLength="48" mask={lasts ? `url(#${id})` : undefined} />
      </svg>
      <svg class="icon" viewBox="0 0 16 16" width="15" height="15"><path d={marks[kind]} pathLength="1" /></svg>
    </span>
    <span class="text">{#if about}<b>{about.label}</b>{/if}{text}{#if act}<span class="ways"><button class="button" onclick={act.run}>{act.label}</button>{#if act.or}<button class="button" onclick={act.or.run}>{act.or.label}</button>{/if}</span>{/if}</span>
  {/key}
  {#if children}<span class="side">{@render children()}</span>{/if}
  {#if onclose}
    <button class="close" aria-label={t('Dismiss')} title={t('Dismiss')} onclick={onclose}>
      <svg viewBox="0 0 12 12" width="12" height="12" aria-hidden="true"><path d="M2 2l8 8M10 2l-8 8" /></svg>
    </button>
  {/if}
</div>

<style>
  .toast {
    --color: light-dark(#1fa37a, #34c795);
    position: relative;
    display: flex;
    gap: 8px;
    align-items: center;
    pointer-events: auto;
    padding: 9px 12px 9px 10px;
    transform-origin: var(--from, 80% 100%);
    isolation: isolate;
  }

  /* By itself, so it can grow while what is on it keeps its shape. */
  .plate {
    position: absolute;
    inset: 0;
    z-index: -1;
    border-radius: 32px;
    background: var(--card) var(--sheen);
    box-shadow: var(--float);
  }

  .side {
    display: flex;
    flex-shrink: 0;
    gap: 8px;
  }

  /* What it said before, on its way out. */
  .toast > :global(.gone) {
    position: absolute;
    margin: 0;
    pointer-events: none;
  }

  .toast > :global(.gone),
  .toast > :global(.gone *) {
    animation: none;
  }

  .bad {
    --color: var(--alert);
  }

  .ask,
  .update,
  .busy {
    --color: var(--tint);
  }

  .seal {
    display: grid;
    flex-shrink: 0;
    place-items: center;
    width: 46px;
    height: 46px;
    border-radius: 50%;
    background: radial-gradient(circle, var(--ink) 15px, transparent 15.5px);
    color: var(--on-ink);
    animation: pop 360ms var(--ease-out);
  }

  .bad .seal {
    background: radial-gradient(circle, var(--alert) 15px, transparent 15.5px);
    color: #1c1c1e;
  }

  svg {
    grid-area: 1 / 1;
    fill: none;
    stroke: currentColor;
    stroke-linecap: round;
    stroke-linejoin: round;
    stroke-width: 1.8;
  }

  .orbit {
    width: 46px;
    height: 46px;
    color: var(--color);
    transform: rotate(-90deg); /* the dots start to go at the top */
  }

  /* Zero-length dashes with round caps draw a ring of dots. */
  .dots {
    stroke-width: 2.8;
    stroke-dasharray: 0 2;
  }

  .left {
    stroke: #fff;
    stroke-width: 6;
    stroke-linecap: butt;
    stroke-dasharray: 48;
    animation: run-out linear forwards;
  }

  .busy .dots {
    stroke-dasharray: 0 2 0 2 0 2 0 2 0 2 0 2 0 2 0 34;
    transform-origin: center;
    animation: orbit 900ms linear infinite;
  }

  .icon path {
    stroke-dasharray: 1;
    animation: sign 320ms var(--ease-out) 120ms backwards;
  }

  .text {
    flex: 1;
    min-width: 0;
    padding-right: 6px;
    font-weight: 500;
    overflow-wrap: anywhere;
    white-space: pre-line;
    text-wrap: pretty;
    user-select: text;
    -webkit-user-select: text;
  }

  .ways {
    display: flex;
    flex-wrap: wrap;
    gap: 7px;
    margin: 7px 0 3px;
  }

  .text b {
    display: block;
    font-weight: 600;
  }

  .close {
    display: grid;
    flex-shrink: 0;
    place-items: center;
    width: 30px;
    height: 30px;
    padding: 0;
    border: 0;
    border-radius: 50%;
    background: none;
    color: var(--quiet);
    transition: background-color 140ms ease, color 140ms ease, transform 140ms var(--ease-out);
  }

  .close:hover {
    background: var(--well);
    color: var(--ink);
  }

  .close:active {
    transform: scale(0.9);
  }

  @keyframes pop {
    from {
      transform: scale(0.6);
    }
  }

  @keyframes sign {
    from {
      stroke-dashoffset: 1;
    }
  }

  @keyframes run-out {
    to {
      stroke-dashoffset: 48;
    }
  }

  @keyframes orbit {
    to {
      transform: rotate(360deg);
    }
  }

  @media (prefers-reduced-motion: reduce) {
    .seal,
    .left,
    .icon path {
      animation: none;
    }

    .busy .dots {
      animation-duration: 4s;
    }

    .close:active {
      transform: none;
    }
  }
</style>
