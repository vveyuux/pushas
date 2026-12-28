<script lang="ts">
  import { prefersReducedMotion } from 'svelte/motion'
  import type { Account } from './api'
  import { hostName } from './hosts'
  import { t } from './i18n.svelte'
  import Picker from './Picker.svelte'

  let {
    account,
    accounts,
    repo,
    none = t('No account'),
    hosts = false,
    onpick,
  }: {
    account: Account | undefined
    accounts: Account[]
    repo: string
    /** What it says when you choose no account. */
    none?: string
    /** Says on which host each account is, where that decides where a repo goes. */
    hosts?: boolean
    onpick: (id: string | null) => void
  } = $props()

  let dot: HTMLElement
  let ring: HTMLElement

  const options = $derived([{ value: '', label: none }, ...accounts.map((a) => ({ value: a.id, label: a.label, note: hosts ? hostName(a.host) : undefined }))])

  function pick(id: string) {
    if (id && id === account?.id) return // without one, the first row can still take a folder off its list
    onpick(id || null)
    if (prefersReducedMotion.current) return
    const easing = 'cubic-bezier(0.23, 1, 0.32, 1)'
    dot.animate({ transform: ['scale(0.5)', 'scale(1.35)', 'scale(1)'] }, { duration: 280, easing })
    ring.animate({ transform: ['scale(0.6)', 'scale(1.5)'], opacity: [1, 0] }, { duration: 420, easing })
  }
</script>

<Picker {options} value={account?.id ?? ''} label={t('Account for {repo}', { repo })} onpick={pick}>
  {#snippet mark(option)}
    <i class="spot" style:--color={accounts.find((a) => a.id === option.value)?.color ?? 'var(--line)'}></i>
  {/snippet}
  <span class={['tag', { empty: !account }]} style:--color={account?.color}>
    <span class="light"><i class="ring" bind:this={ring}></i><i class="dot" bind:this={dot}></i></span>
    {#key account?.id}<span class="label">{account?.label ?? t('Choose account')}</span>{/key}
  </span>
</Picker>

<style>
  .tag {
    --color: var(--alert);
    position: relative;
    display: flex;
    align-items: center;
    gap: 9px;
    flex-shrink: 0;
    width: var(--tag-width, 158px);
    height: 32px;
    padding: 0 14px 0 12px;
    border-radius: 16px;
    background: var(--tile) var(--sheen);
    box-shadow: var(--key);
    font-weight: 500;
    transition: background-color 140ms ease, box-shadow 140ms ease, transform 140ms var(--ease-out);
  }

  .empty {
    color: var(--quiet);
  }

  .light {
    display: grid;
    flex-shrink: 0;
  }

  .light i {
    grid-area: 1 / 1;
    place-self: center;
    border-radius: 50%;
  }

  .dot {
    width: 10px;
    height: 10px;
    background: var(--color);
    box-shadow: var(--led), 0 0 7px color-mix(in srgb, var(--color) 70%, transparent);
    transition: background-color 180ms ease;
  }

  .ring {
    width: 20px;
    height: 20px;
    margin: -5px;
    border: 2px dotted var(--color);
    opacity: 0;
  }

  .label {
    animation: swap 260ms var(--ease-out);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .tag:hover {
    background-color: var(--tile-hover);
  }

  .tag:active,
  :global([aria-expanded='true']) > .tag {
    box-shadow: var(--pressed);
  }

  .spot {
    width: 10px;
    height: 10px;
    border-radius: 50%;
    background: var(--color);
    box-shadow: var(--led);
  }

  @media (prefers-reduced-motion: reduce) {
    .label {
      animation: none;
    }
  }
</style>
