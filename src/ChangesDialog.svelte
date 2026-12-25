<script lang="ts">
  import { changes } from './changes'
  import { language, t } from './i18n.svelte'
  import { leave } from './leave'
  import Letter from './Letter.svelte'

  let { onclose }: { onclose: () => void } = $props()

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
    const end = list.scrollTop + list.clientHeight >= list.scrollHeight - 2 && list.scrollTop > 0
    const sections = [...list.children] as HTMLElement[]
    at = end ? sections.length - 1 : sections.findLastIndex((s, i) => !i || s.offsetTop - list.offsetTop <= list.scrollTop + 60)
  }
</script>

<dialog
  {@attach (node) => node.showModal()}
  out:leave|global
  {onclose}
  oncancel={(e) => (e.preventDefault(), onclose())}
  aria-labelledby="changes-title"
>
  <header>
    <h2 id="changes-title">{t("What's new")}</h2>
    <div class="number" aria-hidden="true">
      {#each changes[at].version as sign, i (i)}
        <span style:--n={i}><Letter label={sign} color="var(--ink)" size={77} /></span>
      {/each}
    </div>
  </header>

  <!-- svelte-ignore a11y_no_noninteractive_tabindex (so the keyboard can scroll it) -->
  <div class="list" bind:this={list} onscroll={read} tabindex="0" role="region" aria-labelledby="changes-title">
    {#each changes as change, n (change.version)}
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

  <footer><button class="button main" onclick={onclose}>{t('Done')}</button></footer>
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
    padding: 22px 24px 30px;
    background:
      radial-gradient(60% 90% at 50% 110%, var(--glow), transparent),
      var(--desk);
  }

  .number {
    display: flex;
    gap: 11px;
    justify-content: center;
    margin-top: 14px;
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
    justify-content: flex-end;
    padding: 14px 24px 20px;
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
