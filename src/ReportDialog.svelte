<script lang="ts">
  import { api } from './api'
  import { changes } from './changes'
  import { t } from './i18n.svelte'
  import { leave, show } from './leave'
  import { play } from './sound.svelte'

  /** Tells the people who make PushAs what went wrong. It shows all of it first, and only opens a page. */
  let { trouble, onopen, onclose }: { /** The last error, without anything that is only yours. */ trouble: string; onopen: (url: string) => void; onclose: () => void } = $props()

  let words = $state('')
  let copied = $state(false)
  // svelte-ignore state_referenced_locally
  let along = $state(`PushAs ${changes[0].version}`)
  api.about().then(
    (about) => (along = [`PushAs ${changes[0].version}`, ...about.filter(Boolean), ...(trouble ? ['', trouble] : [])].join('\n')),
    () => {},
  )

  const text = $derived([words.trim(), along.trim() && `\`\`\`\n${along.trim().replaceAll('```', "'''")}\n\`\`\``].filter(Boolean).join('\n\n'))
  const title = $derived((words.trim().split('\n')[0] || trouble.split('\n')[0] || 'Problem').slice(0, 90))
  // shortcut: GitHub takes no longer link than about 8000 signs, use Copy for more
  const link = $derived(`https://github.com/vveyuux/pushas/issues/new?title=${encodeURIComponent(title)}&body=${encodeURIComponent(text.slice(0, 2200))}`)

  async function copy() {
    await navigator.clipboard.writeText(text)
    play.success()
    copied = true
  }
</script>

<dialog {@attach show} out:leave|global {onclose} oncancel={(e) => (e.preventDefault(), onclose())} aria-labelledby="report-title">
  <h2 id="report-title">{t('Report a problem')}</h2>
  <p>{t('This opens a page on GitHub with what you write here. Nothing is sent until you press the button there, and then everybody can read it.')}</p>
  <!-- svelte-ignore a11y_autofocus -->
  <textarea class="field" rows="4" autofocus aria-label={t('What went wrong?')} placeholder={t('What did you do, and what happened then?')} bind:value={words}></textarea>
  <label for="along">{t('This goes along. Names, emails, repos and folders are taken out. Change or delete what you like.')}</label>
  <div class="glass screen"><textarea id="along" rows="6" spellcheck="false" bind:value={along}></textarea></div>
  <footer>
    <button class="button copy" onclick={copy}>{copied ? t('Copied') : t('Copy')}</button>
    <button class="button" onclick={onclose}>{t('Cancel')}</button>
    <button class="button main" disabled={!text} onclick={() => (onopen(link), onclose())}>{t('Go on to GitHub')}</button>
  </footer>
</dialog>

<style>
  dialog {
    width: min(540px, calc(100vw - 24px));
    max-height: calc(100vh - 32px);
  }

  dialog[open] {
    display: flex;
    flex-direction: column;
    gap: 14px;
  }

  p,
  label {
    color: var(--quiet);
    text-wrap: pretty;
  }

  h2 + p {
    margin-top: -8px;
  }

  label {
    margin-bottom: -6px;
    font-size: 13.5px;
  }

  textarea {
    flex-shrink: 0;
    color: inherit;
    font: inherit;
    resize: none;
  }

  .glass {
    flex-shrink: 1;
    min-height: 74px;
    border-radius: 14px;
  }

  .glass textarea {
    display: block;
    width: 100%;
    height: 100%;
    padding: 12px 15px;
    border: 0;
    border-radius: inherit;
    background: none;
    font-family: ui-monospace, 'SF Mono', Menlo, Consolas, monospace;
    font-size: 12.5px;
    line-height: 19px;
  }

  footer {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
    justify-content: flex-end;
  }

  .copy {
    margin-right: auto;
  }
</style>
