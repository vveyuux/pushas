<script lang="ts">
  import type { Snippet } from 'svelte'
  import { prefersReducedMotion } from 'svelte/motion'
  import { cubicOut } from 'svelte/easing'
  import { fly } from 'svelte/transition'
  import type { Act } from './api'
  import { t } from './i18n.svelte'

  /** A short message, in the corner or beside what you pressed, with the same seal as the account cards. */
  let {
    text,
    about,
    kind,
    here = false,
    lasts,
    act,
    onclose,
    children,
  }: {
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
  const show = (node: HTMLElement) => {
    if (!here) return fly(node, { y: prefersReducedMotion.current ? 0 : 16, duration: 200 })
    return { duration: 180, easing: cubicOut, css: (t: number) => `opacity: ${t}; transform: scale(${prefersReducedMotion.current ? 1 : 0.9 + t * 0.1})` }
  }
</script>

<div
  class={['toast', kind]}
  style:--color={kind === 'good' ? about?.color : undefined}
  role={kind === 'bad' ? 'alert' : 'status'}
  transition:show
>
  {#key text}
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
  {@render children?.()}
  {#if onclose}
    <button class="close" aria-label={t('Dismiss')} title={t('Dismiss')} onclick={onclose}>
      <svg viewBox="0 0 12 12" width="12" height="12" aria-hidden="true"><path d="M2 2l8 8M10 2l-8 8" /></svg>
    </button>
  {/if}
</div>

<style>
  .toast {
    --color: light-dark(#1fa37a, #34c795);
    display: flex;
    gap: 8px;
    align-items: center;
    pointer-events: auto;
    padding: 9px 12px 9px 10px;
    border-radius: 32px;
    background: var(--card) var(--sheen);
    box-shadow: var(--float);
    transform-origin: var(--from);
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
