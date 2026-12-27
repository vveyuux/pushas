<script lang="ts">
  import { revealItemInDir } from '@tauri-apps/plugin-opener'
  import Film from './Film.svelte'
  import { follow } from './follow'
  import { help } from './help'
  import { answer, language, setLanguage, t, type Text } from './i18n.svelte'
  import { leave } from './leave'
  import Segments from './Segments.svelte'
  import { play } from './sound.svelte'

  let { dir, onopen, onclose }: { dir: string; onopen: (topic: string) => void; onclose: () => void } = $props()

  /** Where to go for what a topic is about. */
  const places: Record<string, Text> = { auto: 'Automatic accounts', look: 'Appearance', storage: 'Storage per project', update: "What's new" }

  let at = $state(0)
  let error = $state('')
  let copied = $state('')

  const topics = $derived(help[language.now])
  const topic = $derived(topics[at])

  function pick(index: number) {
    if (index === at) return
    at = index
    error = copied = ''
    play.tick(index)
  }

  function onkeydown(event: KeyboardEvent & { currentTarget: HTMLElement }) {
    const step = { ArrowDown: 1, ArrowRight: 1, ArrowUp: -1, ArrowLeft: -1 }[event.key]
    if (!step) return
    event.preventDefault()
    pick((at + step + topics.length) % topics.length)
    event.currentTarget.querySelectorAll('button')[at].focus()
  }

  /** Whole commands can be copied, not the parts and messages of git. */
  const command = (code: string) => /^(git (config|reflog)|gh|ssh-add)\b/.test(code)

  async function copy(code: string) {
    await navigator.clipboard.writeText(code)
    play.success()
    copied = code
  }

  /** On a narrow window the topics are a row that scrolls. */
  const reveal = (on: boolean) => (button: HTMLElement) => {
    if (on) button.scrollIntoView({ block: 'nearest', inline: 'center' })
  }
</script>

<dialog
  {@attach (node) => node.showModal()}
  out:leave|global
  {onclose}
  oncancel={(e) => (e.preventDefault(), onclose())}
  aria-labelledby="help-title"
>
  <div class="side">
    <h2 id="help-title">{t('How it works')}</h2>
    <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
    <nav aria-label={t('Topics')} {onkeydown} {@attach follow(at)}>
      <span class="marker"></span>
      {#each topics as option, i (option.id)}
        <button class={{ on: i === at }} data-group={option.group} aria-current={i === at} tabindex={i === at ? 0 : -1} onclick={() => pick(i)} {@attach reveal(i === at)}>
          {option.name}
        </button>
      {/each}
    </nav>
  </div>

  <div class="page">
    <div class="stage screen">
      {#key topic}
        <Film id={topic.id} />
      {/key}
    </div>

    <div class="answer" aria-live="polite">
      {#key topic}
        <h3>{topic.name}</h3>
        {#each topic.text as line, i (i)}
          <p style:--n={i + 1}>
            {#each line.split('`') as part, n (n)}{#if n % 2 && command(part)}<button class="copy" title={t('Copy {command}', { command: part })} onclick={() => copy(part)}><code>{part}</code>{#if copied === part}<span>{t('Copied')}</span>{/if}</button>{:else if n % 2}<code>{part}</code>{:else}{part}{/if}{/each}
          </p>
        {/each}
        {#if topic.id in places}
          <button class="button" style:--n={3} onclick={() => onopen(topic.id)}>{t('Open {name}', { name: t(places[topic.id]) })}</button>
        {:else if topic.id === 'data'}
          <button class="button" style:--n={3} onclick={() => revealItemInDir(dir).catch((e) => (error = answer(String(e))))}>
            {t('Show settings folder')}
          </button>
        {/if}
        {#if error}<p class="error" role="alert">{error}</p>{/if}
      {/key}
    </div>

    <footer>
      <Segments
        label={t('Language')}
        options={[
          { name: 'English', value: 'en' },
          { name: 'ไทย', value: 'th' },
        ]}
        value={language.now}
        onpick={setLanguage}
      />
      <button class="button main" onclick={onclose}>{t('Done')}</button>
    </footer>
  </div>
</dialog>

<style>
  dialog {
    width: min(860px, calc(100vw - 24px));
    height: min(670px, calc(100vh - 32px));
    max-height: none;
    padding: 0;
    overflow: hidden;
  }

  dialog[open] {
    display: flex;
  }

  .side {
    display: flex;
    flex-shrink: 0;
    flex-direction: column;
    gap: 14px;
    width: 244px;
    padding: 20px 0 0 12px;
    background: var(--panel) var(--sheet);
    box-shadow: 1px 0 0 var(--rim), 2px 0 0 var(--hi);
  }

  h2 {
    padding-left: 12px;
  }

  nav {
    position: relative;
    display: flex;
    flex: 1;
    flex-direction: column;
    gap: 1px;
    padding: 1px 9px 14px 1px;
    overflow-y: auto;
    scrollbar-gutter: stable;
  }

  nav button {
    position: relative;
    scroll-margin: 28px 12px 14px; /* the heading above it too */
    flex-shrink: 0;
    padding: 6px 12px;
    border: 0;
    border-radius: 10px;
    background: none;
    color: var(--quiet);
    font-weight: 500;
    text-align: left;
    white-space: nowrap;
    transition: color 180ms ease;
  }

  nav button:hover,
  nav .on {
    color: var(--ink);
  }

  /* The heading of a group. Not an element of its own, the marker counts them. */
  [data-group]::before {
    content: attr(data-group);
    position: absolute;
    bottom: 100%;
    left: 12px;
    padding-bottom: 4px;
    color: var(--quiet);
    font-size: 12px;
    opacity: 0.8;
    pointer-events: none;
  }

  [data-group] {
    margin-top: 34px;
  }

  .marker + [data-group] {
    margin-top: 22px;
  }

  nav button:focus-visible {
    outline-offset: -2px;
  }

  .marker {
    position: absolute;
    top: 0;
    left: 0;
    border-radius: 10px;
    background: var(--tile) var(--sheen);
    box-shadow: var(--key);
    transition: transform 320ms var(--ease-out), width 320ms var(--ease-out), height 320ms var(--ease-out);
  }

  .page {
    display: flex;
    flex: 1;
    flex-direction: column;
    min-width: 0;
  }

  .stage {
    position: relative;
    display: grid;
    flex-shrink: 0;
    align-items: center;
    height: 200px;
    margin: 14px 14px 0;
    padding: 0 20px;
    border-radius: 14px;
  }

  .answer {
    display: flex;
    flex: 1;
    flex-direction: column;
    gap: 8px;
    align-items: flex-start;
    min-height: 0;
    padding: 17px 24px 8px;
    overflow-y: auto;
    user-select: text;
    -webkit-user-select: text;
  }

  .answer > * {
    flex-shrink: 0;
    animation: arrive 300ms var(--ease-out) calc(40ms + var(--n, 0) * 50ms) backwards;
  }

  h3 {
    margin: 0;
    font-size: 18px;
    font-weight: 600;
  }

  .answer p {
    max-width: 62ch;
    font-size: 15px;
    line-height: 1.55;
    text-wrap: pretty;
  }

  .answer p:lang(th) {
    line-height: 1.75;
  }

  .answer p + p {
    color: var(--quiet);
  }

  .answer .error {
    color: var(--alert-text);
  }

  code {
    padding: 2px 6px;
    border-radius: 6px;
    background: var(--well);
    color: var(--ink);
    font: 0.88em ui-monospace, 'Cascadia Code', Menlo, monospace;
    -webkit-box-decoration-break: clone;
    box-decoration-break: clone;
  }

  .copy {
    padding: 0;
    border: 0;
    border-radius: 6px;
    background: none;
    color: inherit;
    font: inherit;
    text-align: left;
    cursor: copy;
  }

  .copy code {
    transition: background-color 140ms ease;
  }

  .copy:hover code {
    background: color-mix(in srgb, var(--ink) 16%, var(--well));
  }

  .copy span {
    margin-left: 6px;
    color: var(--ink);
    font-size: 13px;
    animation: arrive 240ms var(--ease-out);
  }

  footer {
    display: flex;
    flex-shrink: 0;
    align-items: center;
    justify-content: space-between;
    padding: 10px 24px 20px;
  }

  @keyframes arrive {
    from {
      opacity: 0;
      transform: translateY(8px);
    }
  }

  @media (max-width: 720px) {
    dialog[open] {
      flex-direction: column;
    }

    .side {
      gap: 10px;
      width: auto;
      padding: 16px 0 0;
    }

    h2 {
      padding-left: 18px;
    }

    nav {
      flex-direction: row;
      padding: 0 10px 10px;
      overflow: auto hidden;
    }

    [data-group]::before {
      display: none;
    }

    nav > button[data-group] {
      margin-top: 0;
    }

    nav::-webkit-scrollbar {
      display: none;
    }

    .page {
      min-height: 0;
    }

    .stage {
      height: 172px;
      margin: 4px 12px 0;
      padding: 0 14px;
    }

    .answer {
      padding: 16px 18px 10px;
    }

    footer {
      padding: 8px 16px 16px;
    }
  }

  @media (prefers-reduced-motion: reduce) {
    .answer > *,
    .copy span {
      animation: none;
    }

    .marker {
      transition: none;
    }
  }
</style>
