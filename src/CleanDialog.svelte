<script lang="ts">
  import Above from './Above.svelte'
  import type { Finished } from './api'
  import { commitCount, t } from './i18n.svelte'
  import { leave, show } from './leave'
  import { play } from './sound.svelte'
  import Stroke from './Stroke.svelte'

  /** Branches nobody needs any more. It chooses those that lose nothing, and you say which ones go. */
  let { branches, onclean, onclose }: { branches: Finished[]; onclean: (names: string[]) => void; onclose: () => void } = $props()

  const safe = (b: Finished) => !b.open && b.why !== 'same' && (b.why !== 'gone' || !b.alone)
  // What needs a look comes last.
  const rows = $derived(branches.toSorted((a, b) => +a.open - +b.open || +safe(b) - +safe(a) || b.at - a.at))
  // svelte-ignore state_referenced_locally
  let going = $state(new Set(branches.filter(safe).map((b) => b.name)))
  let swept = $state(false)

  const why = (b: Finished) =>
    b.open
      ? t('You are using it')
      : b.why === 'merged'
        ? t('Merged')
        : b.why === 'squashed'
          ? t('Merged as one commit')
          : b.why === 'same'
            ? t('Nothing of its own yet')
            : b.alone
              ? t('{commits} only here', { commits: commitCount(b.alone) })
              : t('Gone on the host')
  const lost = $derived(branches.filter((b) => going.has(b.name) && b.why === 'gone' && b.alone).length)

  function toggle(name: string) {
    const next = new Set(going)
    if (!next.delete(name)) next.add(name)
    going = next
    play.flip(next.has(name))
  }

  async function clean() {
    if (swept || !going.size) return
    swept = true
    play.slide()
    await new Promise((done) => setTimeout(done, 340)) // until they fell off
    onclose()
    onclean([...going])
  }
</script>

<dialog {@attach show} out:leave|global {onclose} oncancel={(e) => (e.preventDefault(), e.stopPropagation(), onclose())} aria-labelledby="clean-title">
  <header>
    <span class="tile"><Stroke name="sweep" size={24} /></span>
    <div>
      <h2 id="clean-title">{t('Clean up branches')}</h2>
      <p>{t('These look done. Only the ones on this computer go, and you can undo it.')}</p>
    </div>
  </header>

  <div class="list" role="group" aria-labelledby="clean-title">
    {#each rows as b, i (b.name)}
      {const on = $derived(going.has(b.name))}
      <button class={['row', { on, going: swept && on }]} role="checkbox" aria-checked={on} disabled={b.open} title={b.subject} style:--n={Math.min(i, 10)} onclick={() => toggle(b.name)}>
        <span class="box"><svg viewBox="0 0 16 16" width="14" height="14" aria-hidden="true"><path d="M3.5 8.5l3 3 6-7" /></svg></span>
        <span class="says"><strong>{b.name}</strong><span>{b.subject}</span></span>
        <b class={{ bad: !b.open && b.why === 'gone' && b.alone > 0 }}>{why(b)}</b>
      </button>
    {/each}
  </div>

  <footer>
    <p class="bad" aria-live="polite">{lost ? t('Some of these have commits that are nowhere else.') : ''}</p>
    <button class="button" onclick={onclose}>{t('Cancel')}</button>
    <button class={['button', lost ? 'danger' : 'main']} disabled={!going.size || swept} onclick={clean}>{going.size === 1 ? t('Delete 1 branch') : t('Delete {n} branches', { n: going.size })}</button>
  </footer>
  <Above />
</dialog>

<style>
  dialog {
    width: min(560px, calc(100vw - 24px));
    max-height: calc(100vh - 32px);
  }

  dialog[open] {
    display: flex;
    flex-direction: column;
    gap: 16px;
  }

  header {
    display: flex;
    gap: 16px;
  }

  .tile {
    display: grid;
    flex-shrink: 0;
    place-items: center;
    width: 46px;
    height: 46px;
    border-radius: 13px;
    background: var(--tile) var(--sheen);
    box-shadow: var(--key);
    color: var(--lamp);
  }

  p {
    color: var(--quiet);
    text-wrap: pretty;
  }

  .list {
    display: grid;
    flex: 0 1 auto;
    gap: 7px;
    align-content: start;
    min-height: 80px;
    max-height: 370px;
    margin: 0 -8px;
    padding: 3px 8px 8px;
    overflow: hidden auto;
  }

  .row {
    display: flex;
    gap: 13px;
    align-items: center;
    min-height: 54px;
    padding: 6px 14px 7px;
    border: 0;
    border-radius: 13px;
    background: var(--well);
    box-shadow: var(--well-shadow);
    text-align: left;
    transition: background-color 180ms ease, box-shadow 180ms ease, opacity 220ms ease, transform 320ms cubic-bezier(0.5, 0, 0.9, 0.6);
    animation: rise 260ms var(--ease-out) calc(var(--n) * 24ms) backwards;
  }

  /* The chosen ones come up as keys. */
  .on {
    background: var(--tile) var(--sheen);
    box-shadow: var(--key);
  }

  .row:disabled {
    opacity: 0.6;
  }

  .going {
    opacity: 0;
    transform: translateY(26px) rotate(1.5deg);
    transition-delay: calc(var(--n) * 16ms);
  }

  @keyframes rise {
    from {
      opacity: 0;
      transform: translateY(8px);
    }
  }

  .box {
    display: grid;
    flex-shrink: 0;
    place-items: center;
    width: 22px;
    height: 22px;
    border-radius: 7px;
    background: var(--well);
    box-shadow: var(--well-shadow);
    color: #fff;
    transition: background-color 160ms ease;
  }

  .on .box {
    background: var(--tint) var(--gloss);
    box-shadow: var(--led);
  }

  .box path {
    fill: none;
    stroke: currentColor;
    stroke-dasharray: 14;
    stroke-dashoffset: 14;
    stroke-linecap: round;
    stroke-linejoin: round;
    stroke-width: 2.2;
    transition: stroke-dashoffset 200ms var(--ease-out);
  }

  .on .box path {
    stroke-dashoffset: 0;
  }

  .says {
    display: grid;
    flex: 1;
    min-width: 0;
    line-height: 19px;
  }

  .says > * {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .says strong {
    font-weight: 500;
  }

  .says span,
  b {
    color: var(--quiet);
    font-size: 12.5px;
  }

  b {
    flex-shrink: 0;
    max-width: 42%;
    font-weight: 500;
    text-align: right;
    text-wrap: balance;
  }

  .bad {
    color: var(--alert-text);
  }

  footer {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
    align-items: center;
    justify-content: flex-end;
  }

  footer p {
    flex: 1 1 180px;
    font-size: 13px;
    line-height: 18px;
  }

  @media (prefers-reduced-motion: reduce) {
    .row {
      animation: none;
    }

    .going {
      transform: none;
    }
  }
</style>
