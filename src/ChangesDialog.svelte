<script lang="ts">
  import { untrack } from 'svelte'
  import { changes } from './changes'
  import { language, t } from './i18n.svelte'
  import { leave, show } from './leave'
  import Letter from './Letter.svelte'
  import { play } from './sound.svelte'

  /** `update` is the version that can be installed, empty when there is none. It checks by itself when `checks` goes up. */
  let { update, checks, oncheck, oninstall, onclose }: { update: string; checks: number; oncheck: () => Promise<string>; oninstall: () => void; onclose: () => void } =
    $props()

  let checking = $state(false)
  let answer = $state('')

  async function check() {
    play.tap()
    checking = true
    answer = ''
    try {
      if (await oncheck()) play.success()
      else answer = t('You have the latest version')
    } catch {
      answer = t("Can't check right now. Try again later.")
    }
    checking = false
  }
  $effect(() => {
    if (checks) untrack(check)
  })

  // The versions before come once the window stands still. All of them at once would hold it up.
  let shown = $state(1)
  $effect(() => {
    const later = setTimeout(() => (shown = changes.length), 450)
    return () => clearTimeout(later)
  })

  let list: HTMLElement
  let at = $state(0) // the version being read, shown in dots

  const kinds = $derived([
    { key: 'new' as const, name: t('New') },
    { key: 'better' as const, name: t('Better') },
    { key: 'fixed' as const, name: t('Fixed') },
  ])
  const date = (day: string) =>
    new Date(`${day}T12:00`).toLocaleDateString(language.now, { day: 'numeric', month: 'long', year: 'numeric' })

  function read() {
    const was = at
    const end = list.scrollTop + list.clientHeight >= list.scrollHeight - 2 && list.scrollTop > 0
    const sections = [...list.children] as HTMLElement[]
    at = end ? sections.length - 1 : sections.findLastIndex((s, i) => !i || s.offsetTop - list.offsetTop <= list.scrollTop + 60)
    if (at !== was) play.roll()
  }
</script>

<dialog
  {@attach show}
  out:leave|global
  {onclose}
  oncancel={(e) => (e.preventDefault(), onclose())}
  aria-labelledby="changes-title"
>
  <header>
    <h2 id="changes-title">{t("What's new")}</h2>
    <div class="number screen" aria-hidden="true">
      {#each changes[at].version as sign, i (i)}
        <span style:--n={i}><Letter label={sign} color="var(--lamp)" size={70} /></span>
      {/each}
    </div>
  </header>

  <!-- svelte-ignore a11y_no_noninteractive_tabindex (so the keyboard can scroll it) -->
  <div class="list" bind:this={list} onscroll={read} tabindex="0" role="region" aria-labelledby="changes-title">
    {#each changes.slice(0, shown) as change, n (change.version)}
      <section>
        <h3>{change.version} <time datetime={change.day}>{date(change.day)}</time>{#if !n}<b>{t('This version')}</b>{/if}</h3>
        {#each kinds.filter(({ key }) => change[key]) as { key, name } (key)}
          <div class="kind">
            <h4>{name}</h4>
            <ul>
              {#each change[key]! as line (line.en)}<li>{line[language.now]}</li>{/each}
            </ul>
          </div>
        {/each}
      </section>
    {/each}
  </div>

  <footer>
    {#if update}
      <button class="button swap" onclick={oninstall}>{t('Update to {version}', { version: update })}</button>
    {:else}
      <button class="button" disabled={checking} onclick={check}>{checking ? t('Checking…') : t('Check for updates')}</button>
    {/if}
    <span class="answer" role="status">{#if answer}<span class="swap">{answer}</span>{/if}</span>
    <button class="button main" onclick={onclose}>{t('Done')}</button>
  </footer>
</dialog>

<style>
  dialog {
    width: min(600px, calc(100vw - 24px));
    height: min(660px, calc(100vh - 32px));
    max-height: none;
    padding: 0;
    overflow: hidden;
  }

  dialog[open] {
    display: flex;
    flex-direction: column;
  }

  header {
    flex-shrink: 0;
    padding: 22px 24px 0;
  }

  .number {
    display: flex;
    gap: 11px;
    justify-content: center;
    margin-top: 14px;
    padding: 24px 0;
    border-radius: 16px;
  }

  .number span {
    display: grid;
    animation: rise 380ms var(--ease-out) calc(var(--n) * 45ms) backwards;
  }

  .list {
    flex: 1;
    padding: 24px 10px 0 24px;
    overflow-y: auto;
    outline: 0; /* it has the focus from the start, so the keys scroll it */
  }

  section {
    padding-bottom: 32px;
  }

  h3 {
    display: flex;
    gap: 10px;
    align-items: baseline;
    margin: 0;
    font-size: 18px;
    font-weight: 600;
  }

  time {
    color: var(--quiet);
    font-size: 14px;
    font-weight: 400;
  }

  b {
    padding: 2px 10px;
    border-radius: 999px;
    background: var(--well);
    box-shadow: var(--well-shadow);
    font-size: 13px;
    font-weight: 500;
  }

  .kind {
    display: grid;
    grid-template-columns: 84px minmax(0, 1fr);
    margin-top: 16px;
  }

  h4 {
    margin: 0;
    color: var(--quiet);
    font-size: 14px;
    font-weight: 500;
  }

  ul {
    display: grid;
    gap: 8px;
    margin: 0;
    padding: 0;
    list-style: none;
  }

  li {
    max-width: 52ch;
    text-wrap: pretty;
  }

  footer {
    display: flex;
    gap: 12px;
    align-items: center;
    padding: 14px 24px 20px;
  }

  footer .button {
    flex-shrink: 0;
  }

  .answer {
    flex: 1;
    color: var(--quiet);
    font-size: 13px;
  }

  .answer .swap {
    white-space: normal;
  }

  @keyframes rise {
    from {
      opacity: 0;
      transform: translateY(10px);
    }
  }

  @media (max-width: 480px) {
    .number {
      gap: 7px;
      zoom: 0.8;
    }

    .kind {
      grid-template-columns: 1fr;
      gap: 6px;
    }
  }

  @media (prefers-reduced-motion: reduce) {
    .number span {
      animation: none;
    }
  }
</style>
