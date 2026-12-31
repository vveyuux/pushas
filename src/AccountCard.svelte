<script lang="ts">
  import { cubicOut } from 'svelte/easing'
  import { prefersReducedMotion } from 'svelte/motion'
  import { slide } from 'svelte/transition'
  import { linked, type Account } from './api'
  import Folder, { shades } from './Folder.svelte'
  import { emailPage, hostName } from './hosts'
  import { repoCount, t } from './i18n.svelte'
  import Letter from './Letter.svelte'
  import Seal from './Seal.svelte'
  import Stroke from './Stroke.svelte'

  let {
    account,
    names,
    n,
    movable,
    selected,
    checking,
    lost,
    onfind,
    onselect,
    oncheck,
    oncopy,
    onopen,
    onconfirm,
    onedit,
    onsign,
    ondelete,
  }: {
    account: Account
    names: string[] // of its repos
    n: number
    /** There are others to change places with. */
    movable: boolean
    selected: boolean
    checking: boolean
    lost: boolean // its key isn't where it was
    onfind: () => void
    onselect: () => void
    oncheck: () => void
    oncopy: () => void
    onopen: (page?: string) => void
    onconfirm: () => void
    onedit: () => void
    onsign: () => void
    ondelete: () => void
  } = $props()

  let card: HTMLElement
  const doubt = $derived(lost || (!!account.username && (!!account.twin || !!account.unsure)))

  let round: HTMLElement

  /** Opening a card can push its buttons out of view. */
  const reveal = () => card.scrollIntoView({ block: 'nearest', inline: 'nearest', behavior: prefersReducedMotion.current ? 'auto' : 'smooth' })

  // The papers hop one after the other when the folder opens or closes.
  let was: boolean | undefined
  $effect(() => {
    if (was !== undefined && was !== selected && !prefersReducedMotion.current) {
      const high = selected ? -15 : -6
      card.querySelectorAll('.paper').forEach((paper, i) => {
        paper.animate({ translate: ['0 0', `0 ${high}px`, '0 2px', '0 0'] }, { duration: 460, delay: i * 45, easing: 'cubic-bezier(0.34, 1.3, 0.64, 1)' })
      })
    }
    was = selected
  })

  // The answer arrives: the button pops and its ring of dots jumps outward.
  let asked = false
  $effect(() => {
    if (asked && !checking && !prefersReducedMotion.current) {
      const easing = 'cubic-bezier(0.23, 1, 0.32, 1)'
      round.animate({ scale: ['0.8', '1.14', '1'] }, { duration: 420, easing })
      round.querySelector('.orbit')!.animate({ scale: ['0.8', '1.3', '1'], rotate: ['-60deg', '0deg'] }, { duration: 620, easing })
    }
    asked = checking
  })
</script>

<article bind:this={card} class={{ selected }} style:--color={account.color} style:--n={n}>
  <Folder papers={names.length ? shades(names, account.color) : [{ name: t('No repos yet'), fill: 'light-dark(#8b8b93, #55555c)' }]} open={selected}>
    {#if names.length || movable}<span class="tab">{#if names.length}{repoCount(names.length)}{/if}{#if movable}<span class="grip" title={t('Drag to change the order')}><Stroke name="grip" size={15} /></span>{/if}</span>{/if}
    <div class="top">
      <button class="pick" aria-pressed={selected} onclick={onselect}>
        <Letter label={account.label} color={account.color} size={42} />
        <span class="who">
          <strong>{account.label}</strong>
          <span>{lost ? t('Its key is gone') : account.username ? t('Pushes as {user}', { user: account.username }) : account.open ? t('{host} takes its key', { host: hostName(account.host) }) : t('Not connected yet')}</span>
        </span>
      </button>

      <button
        bind:this={round}
        class={['check', { checking, doubt, connected: linked(account) }]}
        aria-label={t('Check connection for {label}', { label: account.label })}
        title={t('Check connection')}
        disabled={checking}
        onclick={lost ? onfind : oncheck}
      >
        <svg class="orbit" viewBox="0 0 52 52" aria-hidden="true">
          <circle cx="26" cy="26" r="23.5" pathLength="48" />
        </svg>
        <svg class="icon" viewBox="0 0 16 16" width="16" height="16" aria-hidden="true">
          {#if doubt}<path d="M8 3v6M8 12.600v.01" />{:else if linked(account)}<path d="M3.5 8.5l3 3 6-7" />{:else}<path d="M8 13V3.5M4 7l4-4 4 4" />{/if}
        </svg>
      </button>
    </div>
    <button class={['seal', { sign: account.sign }]} title={t("Every commit is signed with {label}'s key", { label: account.label })} aria-label={t('Signature of {label}', { label: account.label })} inert={!account.sign} onclick={onsign}><Seal label={account.label} color={account.color} size={26} /></button>

    <span class={['commits', { doubt: doubt && !lost }]} title={account.email}>{t('Commits as {email}', { email: account.email })}</span>

    {#if selected}
      <div class="more" transition:slide={{ duration: prefersReducedMotion.current ? 0 : 340, easing: cubicOut }} onintroend={reveal}>
        {#if lost}
          <p class="doubt">{t("Repos with this account can't push until PushAs knows where the key is.")}</p>
          <button class="button main" onclick={onfind}>{t('Find it')}</button>
        {:else if account.twin}
          <p class="doubt">{t('{twin} also pushes as {user}. For a second {host} user, choose a key that belongs to them.', { twin: account.twin, user: account.username!, host: account.host })}</p>
        {:else if doubt}
          <p class="doubt">
            {t("Is {email} on {user}'s {host} account? The connection only proves whose key it is, not whose email. If not, edit the email or choose another key.", {
              email: account.email,
              user: account.username!,
              host: account.host,
            })}
          </p>
          <button class="button main" onclick={() => onopen(emailPage(account.host))}>{t('See emails on {host}', { host: account.host })}</button>
          <button class="button" onclick={onconfirm}>{t('Yes, it is')}</button>
        {/if}
        {#if !lost && !linked(account) && account.public_key}
          <p>{t("To connect, add the public key to {host}, then press the round button. If it's already there, just press it.", { host: account.host })}</p>
          <button class="button main" onclick={oncopy}>{t('Copy public key')}</button>
          <button class="button" onclick={() => onopen()}>{t('Open {host}', { host: account.host })}</button>
        {/if}
        {#if account.door && !lost}<p>{t('Port 22 did not answer, so this account goes through port 443. The round button tries port 22 again.')}</p>{/if}
        <button class="button" onclick={onedit}>{t('Edit')}</button>
        <button class="button" onclick={onsign}>{t('Signature')}</button>
        <button class="button danger" onclick={ondelete}>{t('Delete')}</button>
      </div>
    {/if}
  </Folder>
</article>

<style>
  article {
    --lift: 9px;
    --turn: 1deg;
    --tilt: -9deg;
    --paper: 112px;
    --back: color-mix(in oklab, var(--color) 62%, var(--card));
    --glass: color-mix(in srgb, color-mix(in oklab, var(--color) 9%, var(--card)) 82%, transparent);
    scroll-margin: 14px 4px 4px;
    animation: arrive 320ms var(--ease-out) calc(var(--n) * 50ms) backwards;
  }

  .selected {
    --tilt: 0deg;
    --glass: color-mix(in srgb, color-mix(in oklab, var(--color) 16%, var(--card)) 90%, transparent);
  }

  @keyframes arrive {
    from {
      opacity: 0;
      transform: translateY(12px);
    }
  }

  .tab {
    position: absolute;
    top: 4px;
    left: 16px;
    color: var(--quiet);
    font-size: 12.5px;
    font-weight: 500;
    display: flex;
    gap: 3px;
    align-items: center;
    height: 19px;
  }

  .grip {
    display: flex;
    cursor: grab;
    opacity: 0;
    transition: opacity 180ms ease;
  }

  .grip :global(path) {
    stroke-width: 2.4;
  }

  article:is(:hover, :focus-within) .grip {
    opacity: 0.75;
  }

  .top {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 25px 14px 0 16px;
  }

  .top,
  .commits {
    transition: transform 160ms var(--ease-out);
  }

  article:has(.pick:active) :is(.top, .commits) {
    transform: scale(0.975);
  }

  .pick {
    display: flex;
    flex: 1;
    align-items: center;
    gap: 14px;
    min-width: 0;
    padding: 0;
    border: 0;
    border-radius: 8px;
    background: none;
    text-align: left;
  }

  .who {
    display: grid;
    min-width: 0;
  }

  .who > * {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .who strong {
    font-size: 17px;
    font-weight: 500;
    letter-spacing: -0.01em;
  }

  .who span {
    color: var(--quiet);
    font-size: 13px;
  }

  .commits {
    display: block;
    padding: 5px 66px 13px 16px; /* the wax has its place, on or off */
    color: var(--quiet);
    font-size: 12.5px;
    overflow-wrap: anywhere; /* never cut off, the whole email matters */
  }

  /* Wax on the plastic. It comes down when signing is on and is lifted off when it isn't. */
  .seal {
    position: absolute;
    top: 79px;
    right: 27px;
    padding: 0;
    border: 0;
    border-radius: 50%;
    background: none;
    opacity: 0;
    rotate: -8deg;
    transform: translateY(-8px) scale(1.25);
    transition: opacity 160ms var(--ease-out), transform 220ms var(--ease-out);
  }

  .seal.sign {
    opacity: 1;
    transform: none;
  }

  .commits.doubt,
  .more .doubt {
    color: var(--alert-text);
  }

  .check {
    display: grid;
    flex-shrink: 0;
    place-items: center;
    width: 52px;
    height: 52px;
    padding: 0;
    border: 0;
    border-radius: 50%;
    background: none;
    color: var(--on-ink);
  }

  /* A round key in a ring of lights. */
  .check::before {
    content: '';
    grid-area: 1 / 1;
    width: 35px;
    height: 35px;
    border-radius: 50%;
    background: var(--ink) var(--gloss);
    box-shadow: var(--inked);
    transition: box-shadow 140ms ease;
  }

  .check:hover:not(:disabled)::before {
    background-color: color-mix(in srgb, var(--ink) 85%, var(--card));
  }

  .check:active::before,
  .checking::before {
    box-shadow: inset 0 3px 6px rgb(0 0 0 / 0.45), 0 1px 0 var(--hi);
  }

  .check:active .icon {
    transform: translateY(1px);
  }

  .check svg {
    position: relative;
    grid-area: 1 / 1;
    fill: none;
    stroke: currentColor;
    stroke-linecap: round;
    stroke-linejoin: round;
    stroke-width: 1.8;
  }

  /* Zero-length dashes with round caps draw a ring of dots. */
  .check .orbit {
    width: 52px;
    height: 52px;
    color: var(--ring);
    stroke-width: 2.6;
    stroke-dasharray: 0 2;
    transition: color 200ms ease;
  }

  .connected .orbit {
    color: var(--color);
    filter: drop-shadow(0 0 2.5px var(--color));
  }

  .check.doubt {
    color: #1c1c1e;
  }

  .check.doubt::before {
    background-color: var(--alert);
  }

  .doubt .orbit {
    color: var(--alert);
  }

  .checking .orbit {
    color: var(--tint);
    stroke-dasharray: 0 2 0 2 0 2 0 2 0 2 0 2 0 2 0 34;
    animation: orbit 900ms linear infinite;
  }

  @keyframes orbit {
    to {
      transform: rotate(360deg);
    }
  }

  .more {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
    padding: 0 14px 14px 16px;
  }

  .more > :global(*) {
    animation: arrive 320ms var(--ease-out) 90ms backwards;
  }

  .more > :global(:nth-child(2)) {
    animation-delay: 140ms;
  }

  .more > :global(:nth-child(n + 3)) {
    animation-delay: 190ms;
  }

  .more p {
    width: 100%;
    margin-bottom: 4px;
    color: var(--quiet);
    overflow-wrap: anywhere;
    user-select: text;
    -webkit-user-select: text;
  }

  /* A shade over the card, so they stand out on every account color. */
  .more > :global(.button:not(.main)) {
    background: color-mix(in srgb, var(--ink) 13%, transparent) var(--sheen);
    box-shadow: var(--key);
  }

  .more > :global(.button:not(.main):hover:not(:disabled)) {
    background-color: color-mix(in srgb, var(--ink) 21%, transparent);
  }

  .danger {
    color: var(--alert-text);
  }

  @media (max-width: 820px) {
    .pick {
      gap: 11px;
    }

    .who strong {
      font-size: 15px;
    }
  }

  @media (prefers-reduced-motion: reduce) {
    article,
    .more > :global(*) {
      animation: none;
    }

    article:has(.pick:active) :is(.top, .commits) {
      transform: none;
    }

    .checking .orbit {
      animation-duration: 4s;
    }
  }
</style>
