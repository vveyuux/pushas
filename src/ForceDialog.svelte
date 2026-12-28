<script lang="ts">
  import { slide } from 'svelte/transition'
  import Above from './Above.svelte'
  import { api, type Forced } from './api'
  import { answer, commitCount, kindOf, t } from './i18n.svelte'
  import { leave, show, smooth } from './leave'
  import Letter from './Letter.svelte'
  import { play } from './sound.svelte'
  import Stroke from './Stroke.svelte'

  /** You and the host have different commits. It shows which ones a force push takes away, before it does. */
  let { path, host, mine, onpull, ondone, onfail, onclose }: { path: string; host: string; mine: Set<string>; onpull: () => void; /** With what takes it back. */ ondone: (count: number, undo: () => Promise<void>) => void; onfail: (error: unknown) => void; onclose: () => void } = $props()

  let plan = $state.raw<Forced>()
  let error = $state('')
  let busy = $state(false)
  let sure = $state(false)

  // Those that are nowhere else come first.
  const leaving = $derived(plan?.leaving.toSorted((a, b) => +a.again - +b.again) ?? [])
  const lost = $derived(leaving.filter((c) => !c.again).length)
  const theirs = $derived(leaving.filter((c) => !c.again && !mine.has(c.email.toLowerCase())).length)
  const risky = $derived(lost > 0 || !!plan?.main)

  const look = () =>
    api.forced(path).then(
      (next) => ([plan, sure] = [next, false]),
      (e) => (onclose(), onfail(e)),
    )
  look()

  async function replace() {
    if (busy || !plan) return
    busy = true
    try {
      const { there, coming } = plan
      await api.replace(path, there)
      const { head } = await api.work(path)
      play.success()
      ondone(coming, () => api.replace(path, head, there))
      return onclose()
    } catch (e) {
      if (kindOf(e) !== 'moved') return onclose(), onfail(e)
      play.fail()
      error = answer(String(e))
      await look()
    }
    busy = false
  }
</script>

<dialog {@attach show} out:leave|global {onclose} oncancel={(e) => (e.preventDefault(), e.stopPropagation(), busy || onclose())} aria-labelledby="force-title">
  <header>
    <Letter label="!" color="var(--alert)" size={42} />
    <div>
      <h2 id="force-title">{t('{host} has other commits than you', { host })}</h2>
      <p>{plan ? t('{name}: a force push takes {gone} off {host} and puts {yours} there.', { name: plan.branch, gone: commitCount(leaving.length), host, yours: commitCount(plan.coming) }) : t('Asking {host} what is there now…', { host })}</p>
    </div>
  </header>

  <div class="list" role="list" aria-label={t('Commits that go')}>
    {#each leaving as c, i (c.id)}
      <div class={['row', { again: c.again }]} role="listitem" style:--n={Math.min(i, 10)}>
        <Stroke name={c.again ? 'done' : 'trash'} size={17} />
        <span class="says"><strong>{c.subject}</strong><span>{c.name} · {c.id.slice(0, 7)}</span></span>
        <b>{c.again ? t('You have it') : t('Only there')}</b>
      </div>
    {/each}
    {#if plan && !leaving.length}<p class="none">{t('Nothing goes away. {host} only gets your new commits.', { host })}</p>{/if}
  </div>

  <div class="tell">
    {#if plan && leaving.length}
      <p class={{ bad: risky }}>
        {#if lost}{t('{commits} will be gone for good.', { commits: commitCount(lost) })}
          {#if theirs}{t('Not all of them are yours, so ask first.')}{/if}
        {:else}{t('You have a version of all of these, so nothing is lost.')}{/if}
        {#if plan.main}{t('This is the main branch, so others have these too.')}{/if}
      </p>
    {/if}
    {#if error}<p class="bad" role="alert" transition:slide={smooth}>{error}</p>{/if}
    {#if risky && leaving.length}
      <div class="sure" transition:slide={smooth}>
        <span id="force-sure">{t('I know what goes away')}</span>
        <button class="toggle" role="switch" aria-checked={sure} aria-labelledby="force-sure" onclick={() => ((sure = !sure), play.flip(sure))}></button>
      </div>
    {/if}
  </div>

  <footer>
    <!-- Enter does what is safe. -->
    <!-- svelte-ignore a11y_autofocus -->
    <button class="button" autofocus disabled={busy} onclick={onclose}>{t('Cancel')}</button>
    <button class="button" disabled={busy} onclick={() => (onclose(), onpull())}>{t('Pull instead')}</button>
    <button class="button danger" disabled={busy || !plan || (risky && leaving.length > 0 && !sure)} onclick={replace}>{t('Force push')}</button>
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
    gap: 14px;
  }

  header {
    display: flex;
    gap: 18px;
  }

  h2 {
    overflow-wrap: anywhere;
  }

  p {
    color: var(--quiet);
    overflow-wrap: anywhere;
    text-wrap: pretty;
  }

  .bad {
    color: var(--alert-text);
  }

  /* As tall while it asks, so nothing jumps when the answer is here. */
  .list {
    flex: 0 1 204px;
    min-height: 80px;
    padding: 6px;
    overflow: hidden auto;
    border-radius: 14px;
    background: var(--well);
    box-shadow: var(--well-shadow);
  }

  .none {
    display: grid;
    place-items: center;
    height: 100%;
    padding: 16px;
    text-align: center;
  }

  .row {
    display: flex;
    gap: 11px;
    align-items: center;
    min-height: 46px;
    padding: 4px 10px;
    animation: rise 260ms var(--ease-out) calc(var(--n) * 24ms) backwards;
  }

  @keyframes rise {
    from {
      opacity: 0;
      transform: translateY(8px);
    }
  }

  .row :global(.stroke) {
    color: var(--alert-text);
  }

  .again :global(.stroke) {
    color: var(--quiet);
  }

  .says {
    display: grid;
    flex: 1;
    min-width: 0;
    line-height: 18px;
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
  .again strong {
    color: var(--quiet);
  }

  .says span,
  b {
    font-size: 12.5px;
  }

  b {
    flex-shrink: 0;
    color: var(--alert-text);
    font-weight: 500;
  }

  .again b {
    color: var(--quiet);
  }

  .tell {
    display: grid;
    gap: 10px;
    min-height: 88px;
    align-content: start;
  }

  .sure {
    display: flex;
    gap: 16px;
    align-items: center;
    justify-content: space-between;
    font-weight: 500;
  }

  footer {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
    justify-content: flex-end;
  }

  @media (prefers-reduced-motion: reduce) {
    .row {
      animation: none;
    }
  }
</style>
