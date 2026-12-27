<script lang="ts">
  import type { Asked } from './ask.svelte'
  import { t } from './i18n.svelte'
  import { leave } from './leave'
  import Letter from './Letter.svelte'
  import { play } from './sound.svelte'

  let { asked }: { asked: Asked } = $props()

  // It stays as it was while it leaves.
  // svelte-ignore state_referenced_locally
  const { title, text, okLabel, kind, answer } = asked
  const risky = kind === 'warning'
  play.tap()
</script>

<dialog class="ask" {@attach (node) => node.showModal()} out:leave|global onclose={() => answer(false)} oncancel={(e) => (e.preventDefault(), e.stopPropagation(), answer(false))} aria-labelledby="ask-title" aria-describedby="ask-text">
  <span class="sign"><Letter label={risky ? '!' : '?'} color={risky ? 'var(--alert)' : 'var(--ink)'} size={42} /></span>
  <h2 id="ask-title">{title}</h2>
  <p id="ask-text">{text}</p>
  <footer>
    <!-- Enter does what is safe. -->
    <!-- svelte-ignore a11y_autofocus -->
    <button class="button" autofocus={risky} onclick={() => answer(false)}>{t('Cancel')}</button>
    <!-- svelte-ignore a11y_autofocus -->
    <button class={['button', risky ? 'danger' : 'main']} autofocus={!risky} onclick={() => answer(true)}>{okLabel}</button>
  </footer>
</dialog>

<style>
  dialog {
    width: min(430px, calc(100vw - 24px));
  }

  dialog[open] {
    display: grid;
    grid-template-columns: auto minmax(0, 1fr);
    align-content: start; /* or WebKit makes the rows as tall as the screen */
    gap: 6px 18px;
  }

  .sign {
    grid-row: span 2;
    padding-top: 3px;
  }

  h2 {
    overflow-wrap: anywhere;
  }

  p {
    color: var(--quiet);
    overflow-wrap: anywhere;
    text-wrap: pretty;
    white-space: pre-line;
  }

  footer {
    display: flex;
    grid-column: 1 / -1;
    gap: 8px;
    justify-content: flex-end;
    margin-top: 16px;
  }
</style>
