<script lang="ts">
  import { slide } from 'svelte/transition'
  import { api, type Shim } from './api'
  import { answer, t } from './i18n.svelte'
  import { leave, show, smooth } from './leave'
  import { play } from './sound.svelte'

  /** The command that opens a repo here from a terminal. */
  let { onclose }: { onclose: () => void } = $props()

  let shim = $state.raw<Shim>()
  let busy = $state(false)
  let error = $state('')
  let copied = $state(false)
  const on = $derived(!!shim?.file)

  api.shim().then((now) => (shim = now), (e) => (error = answer(String(e))))

  async function set(next: boolean) {
    const was = shim
    busy = true
    error = ''
    copied = false
    play.flip(next)
    shim = { file: next ? '' : null, fixed: false, line: null }
    try {
      shim = await api.setShim(next)
    } catch (e) {
      shim = was
      error = answer(String(e))
      play.fail()
    }
    busy = false
  }

  async function copy(line: string) {
    await navigator.clipboard.writeText(line)
    play.success()
    copied = true
  }
</script>

<dialog {@attach show} out:leave|global {onclose} oncancel={(e) => (e.preventDefault(), onclose())} aria-labelledby="shim-title">
  <h2 id="shim-title">{t('PushAs in the terminal')}</h2>
  <p>{t('Type this in the folder of a repo, and it opens here. A repo that is new to PushAs goes into the list.')}</p>
  <div class={['glass screen', { on: on || shim?.file === '' }]} aria-hidden="true">
    <span><i>~/code/shop $</i> <b>pushas .</b></span>
  </div>
  <div class="row">
    <div class="text">
      <strong>{t('The command pushas')}</strong>
      <span>{shim?.fixed ? t('It came with PushAs, so it works already.') : shim?.file || t('A small file that opens PushAs. Off takes it away again.')}</span>
    </div>
    <button class="toggle" role="switch" aria-checked={shim?.file !== null && !!shim} aria-label={t('The command pushas')} disabled={!shim || busy || shim.fixed} onclick={() => set(!on)}></button>
  </div>
  {#if shim?.line}
    {const line = $derived(shim.line)}
    <div class="more" transition:slide={smooth}>
      <p>{t('Your terminal does not look in that folder yet. Add this line to the settings of your shell, like ~/.zshrc, and open a new terminal.')}</p>
      <button class="line" title={t('Copy {command}', { command: line })} onclick={() => copy(line)}><code>{line}</code><span>{copied ? t('Copied') : t('Copy')}</span></button>
    </div>
  {/if}
  {#if error}<p class="error" role="alert" transition:slide={smooth}>{error}</p>{/if}
  <footer><button class="button main" onclick={onclose}>{t('Done')}</button></footer>
</dialog>

<style>
  dialog {
    width: min(480px, calc(100vw - 24px));
  }

  p,
  .text span {
    color: var(--quiet);
    text-wrap: pretty;
  }

  h2 + p {
    margin: 6px 0 16px;
  }

  .glass {
    padding: 22px 20px;
    border-radius: 16px;
    font-family: ui-monospace, 'SF Mono', Menlo, Consolas, monospace;
    font-size: 16px;
    white-space: nowrap;
  }

  i {
    color: var(--quiet);
    font-style: normal;
  }

  b {
    color: var(--quiet);
    font-weight: 500;
    transition: color 260ms ease, text-shadow 260ms ease;
  }

  .on b {
    color: var(--lamp);
    text-shadow: 0 0 14px color-mix(in srgb, var(--tint) 70%, transparent);
  }

  .row {
    display: flex;
    gap: 16px;
    align-items: center;
    margin-top: 18px;
  }

  .text {
    display: grid;
    flex: 1;
    min-width: 0;
  }

  .text strong {
    font-weight: 500;
  }

  .text span {
    font-size: 13.5px;
    overflow-wrap: anywhere;
  }

  .more p {
    padding-top: 16px;
  }

  .line {
    display: flex;
    gap: 12px;
    align-items: center;
    justify-content: space-between;
    width: 100%;
    margin: 10px 0 4px;
    padding: 9px 13px;
    border: 0;
    border-radius: 12px;
    background: var(--well);
    box-shadow: var(--well-shadow);
    text-align: left;
  }

  code {
    min-width: 0;
    font-size: 12.5px;
    overflow-wrap: anywhere;
  }

  .line span {
    flex-shrink: 0;
    color: var(--lamp);
    font-size: 13px;
    font-weight: 500;
  }

  .error {
    padding-top: 12px;
    color: var(--alert-text);
    overflow-wrap: anywhere;
  }

  footer {
    display: flex;
    justify-content: flex-end;
    margin-top: 22px;
  }
</style>
