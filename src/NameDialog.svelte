<script lang="ts" module>
  export type Field = { key: string; label: string; value?: string; hint?: string; area?: boolean; optional?: boolean; /** Has no spaces, as the name of a branch. */ name?: boolean }
  export type Question = {
    title: string
    note?: string
    fields: Field[]
    toggle?: { key: string; label: string; on: boolean }
    ok: string
    /** Gives back what went wrong. */
    run: (values: Record<string, string>, on: boolean) => Promise<string>
  }
</script>

<script lang="ts">
  import { slide } from 'svelte/transition'
  import Above from './Above.svelte'
  import { t } from './i18n.svelte'
  import { leave } from './leave'
  import { play } from './sound.svelte'

  /** Asks for a name or two before something is made. */
  let { question, onclose }: { question: Question; onclose: () => void } = $props()

  // svelte-ignore state_referenced_locally
  let values = $state(Object.fromEntries(question.fields.map((f) => [f.key, f.value ?? ''])))
  // svelte-ignore state_referenced_locally
  let on = $state(question.toggle?.on ?? false)
  let busy = $state(false)
  let error = $state('')
  const ready = $derived(question.fields.every((f) => f.optional || values[f.key].trim()))

  async function submit(event: SubmitEvent) {
    event.preventDefault()
    if (busy || !ready) return
    busy = true
    error = await question.run(Object.fromEntries(Object.entries(values).map(([key, value]) => [key, value.trim()])), on)
    busy = false
    if (error) play.fail()
    else onclose()
  }
</script>

<dialog {@attach (node) => node.showModal()} out:leave|global {onclose} oncancel={(e) => (e.preventDefault(), e.stopPropagation(), busy || onclose())} aria-labelledby="name-title">
  <form onsubmit={submit}>
    <h2 id="name-title">{question.title}</h2>
    {#if question.note}<p>{question.note}</p>{/if}
    {#each question.fields as field, i (field.key)}
      <label>
        <span>{field.label}{#if field.optional}<small>{t('optional')}</small>{/if}</span>
        {#if field.area}
          <textarea class="field" rows="3" placeholder={field.hint} bind:value={values[field.key]}></textarea>
        {:else}
          <!-- svelte-ignore a11y_autofocus -->
          <input class="field" autofocus={!i} autocomplete="off" autocapitalize="off" spellcheck="false" placeholder={field.hint} bind:value={() => values[field.key], (v) => (values[field.key] = field.name ? v.replace(/\s+/g, '-') : v)} />
        {/if}
      </label>
    {/each}
    {#if question.toggle}
      <div class="row">
        <span id="name-toggle">{question.toggle.label}</span>
        <button type="button" class="toggle" role="switch" aria-checked={on} aria-labelledby="name-toggle" onclick={() => ((on = !on), play.flip(on))}></button>
      </div>
    {/if}
    {#if error}<p class="error" role="alert" transition:slide={{ duration: 200 }}>{error}</p>{/if}
    <footer>
      <button type="button" class="button" disabled={busy} onclick={onclose}>{t('Cancel')}</button>
      <button class="button main" disabled={busy || !ready}>{question.ok}</button>
    </footer>
  </form>
  <Above />
</dialog>

<style>
  dialog {
    width: min(430px, calc(100vw - 24px));
  }

  form {
    display: grid;
    gap: 16px;
  }

  h2 {
    overflow-wrap: anywhere;
  }

  p {
    margin-top: -10px;
    color: var(--quiet);
    text-wrap: pretty;
  }

  label {
    display: grid;
    gap: 6px;
  }

  label > span {
    font-weight: 500;
  }

  small {
    margin-left: 8px;
    color: var(--quiet);
    font-size: 13px;
    font-weight: 400;
  }

  textarea {
    color: inherit;
    font: inherit;
    resize: none;
  }

  .row {
    display: flex;
    gap: 16px;
    align-items: center;
    justify-content: space-between;
    font-weight: 500;
  }

  .error {
    margin: 0;
    color: var(--alert-text);
    overflow-wrap: anywhere;
  }

  footer {
    display: flex;
    gap: 8px;
    justify-content: flex-end;
    margin-top: 4px;
  }
</style>
