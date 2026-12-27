<script lang="ts">
  import { untrack } from 'svelte'
  import { prefersReducedMotion } from 'svelte/motion'
  import { fly, slide } from 'svelte/transition'
  import { api, type Account } from './api'
  import { hues, paint, read, turned } from './color'
  import HostPicker from './HostPicker.svelte'
  import Knob from './Knob.svelte'
  import { hostName, hosts, login } from './hosts'
  import { leave, smooth } from './leave'
  import Picker, { type Option } from './Picker.svelte'
  import { answer, t } from './i18n.svelte'
  import Letter from './Letter.svelte'
  import { play } from './sound.svelte'

  let {
    account,
    keys,
    seen,
    onsaved,
    onclose,
  }: {
    account: Account
    keys: string[]
    seen: string[] // hosts the listed repos use
    onsaved: (id: string) => void
    onclose: () => void
  } = $props()

  let draft = $state(untrack(() => ({ ...account })))
  let error = $state('')
  let saving = $state(false)
  const isNew = untrack(() => !account.id)
  let { hue, tone } = $state(untrack(() => read(account.color)))
  let tuning = $state(false)
  const choices = untrack(() => (hues.includes(hue) ? hues : [hue, ...hues.slice(1)]))
  const options = untrack(() => (account.key && !keys.includes(account.key) ? [account.key, ...keys] : keys))
  const keyOptions: Option[] = [
    { value: '', label: t('Create a new key') },
    ...options.map((key) => ({ value: key, label: key.split(/[\\/]/).pop()! })),
  ]

  let rejected = $state(false)
  const asks = $derived(login(draft.host))

  /** The dot letters only cover A to Z and 0 to 9, so the label has to start with one of those. */
  function keepEnglish(input: HTMLInputElement) {
    const clean = input.value.replace(/[^ -~]/g, '').replace(/^[^A-Za-z0-9]+/, '')
    rejected = clean !== input.value
    if (rejected) {
      input.value = clean
      const shake = [0, -5, 4, -2, 0].map((x) => `translateX(${x}px)`)
      if (!prefersReducedMotion.current) input.animate({ transform: shake }, 240)
    }
    draft.label = clean
  }

  async function save(event: SubmitEvent) {
    event.preventDefault()
    saving = true
    error = ''
    try {
      onsaved(await api.saveAccount($state.snapshot(draft)))
    } catch (e) {
      error = answer(String(e))
      play.fail()
    } finally {
      saving = false
    }
  }
</script>

{#snippet keyMark(option: Option)}
  <svg class="key" viewBox="0 0 16 16" width="16" height="16" aria-hidden="true">
    <path d={option.value ? 'M9.500 6.500a3 3 0 1 0-2.200 2.900l.700.700h1.500v1.500H11v1.500h2.500v-2L9.300 7.400' : 'M8 3v10M3 8h10'} />
  </svg>
{/snippet}

<dialog
  {@attach (node) => node.showModal()}
  out:leave|global
  {onclose}
  oncancel={(e) => {
    // Escape closes what floats on top first, then the dialog.
    e.preventDefault()
    if (tuning) tuning = false
    else onclose()
  }}
  onpointerdown={(e) => {
    const target = e.target as Element
    if (!target.closest('fieldset')) tuning = false
  }}
  aria-labelledby="account-title"
>
  <form onsubmit={save}>
    <header>
      <h2 id="account-title">{isNew ? t('Add account') : t('Edit {label}', { label: account.label })}</h2>
      <span class="screen"><Letter label={draft.label} color={draft.color} size={56} /></span>
    </header>

    <label>
      <span class="title">
        {t('Label')}
        <span id="label-hint" aria-live="polite">
          {#if rejected}
            <span class="reason" transition:fly={{ x: prefersReducedMotion.current ? 0 : 12, duration: 200 }}>{t('English letters and numbers only')}</span>
          {/if}
        </span>
      </span>
      <input
        class="field"
        value={draft.label}
        oninput={(e) => !(e as unknown as InputEvent).isComposing && keepEnglish(e.currentTarget)}
        oncompositionend={(e) => keepEnglish(e.currentTarget)}
        placeholder="Work"
        required
        maxlength="40"
        pattern="[A-Za-z0-9][ -~]*"
        title={t('Use English letters and numbers')}
        aria-describedby="label-hint"
      />
    </label>

    <fieldset>
      <legend>{t('Color')}</legend>
      {#each choices as choice, i (choice)}
        <!-- Clicking the chosen color again opens the knob. -->
        <label class="swatch" style:--color={choice === hue ? draft.color : paint(choice, 6)}>
          <input
            type="radio"
            name="color"
            checked={choice === hue}
            aria-label={t('Color {n}', { n: i + 1 })}
            onclick={() => {
              if (choice === hue) {
                tuning = !tuning
                play.tap()
                return
              }
              hue = choice
              draft.color = paint(hue, tone)
              play.tick(i + 1)
            }}
          />
          <svg viewBox="0 0 16 16" width="15" height="15" aria-hidden="true"><path d="M3 13l.7-2.8L11 2.900l2.100 2.100-7.300 7.300z" /></svg>
        </label>
      {/each}
      <button type="button" class={['button', 'tune', { tuning }]} aria-expanded={tuning} onclick={() => ((tuning = !tuning), play.tap())}>
        <span class="mini" style:--color={draft.color} style:transform="rotate({turned(tone)}deg)"></span>
        {t('Shade')}
      </button>
      <Knob
        open={tuning}
        {hue}
        {tone}
        onchange={(next) => {
          tone = next
          draft.color = paint(hue, tone)
        }}
      />
    </fieldset>

    <div class="pair">
      <label>
        {t('Name on commits')}
        <input class="field" bind:value={draft.name} required autocomplete="off" />
      </label>
      <label>
        {t('Email on commits')}
        <input class="field" type="email" bind:value={draft.email} required autocomplete="off" />
      </label>
    </div>

    <div class="pair">
      <div class="group">
        <span aria-hidden="true">{t('Git host')}</span>
        <HostPicker bind:value={draft.host} bind:user={draft.user} bind:port={draft.port} {seen} />
      </div>
      <div class="group">
        <span aria-hidden="true">{t('SSH key')}</span>
        <Picker options={keyOptions} value={draft.key} label={t('SSH key')} class="field choice" onpick={(key) => ((draft.key = key), play.tap())} mark={keyMark}>
          {#key draft.key}<span class="swap">{keyOptions.find((o) => o.value === draft.key)?.label}</span>{/key}
        </Picker>
      </div>
    </div>
    <div class="hint">
      {#if asks || draft.user || (draft.host && !hosts.some((h) => h.host === draft.host))}
        <label class="user" transition:slide={smooth}>
          {asks === 'key ID' ? t('SSH key ID') : asks ? t('Your name on {host}', { host: hostName(draft.host) }) : t('SSH user')}
          <input class="field" bind:value={draft.user} required={asks === 'name'} placeholder={asks === 'key ID' ? 'APKA…' : asks ? 'ann' : 'git'} autocomplete="off" autocapitalize="off" spellcheck="false" />
        </label>
      {/if}
      {#if asks === 'key ID' && !draft.user}
        {t('AWS gives the key an ID when you add it there. Leave this empty for now, and fill it in then.')}
      {:else if draft.key}
        {t('PushAs uses this key where it is. If your {host} account already has it, just check the connection next.', { host: draft.host })}
      {:else}
        {t('The new key goes in your .ssh folder and has no passphrase. You add it to {host} next.', { host: draft.host })}
      {/if}
    </div>

    {#if error}<p class="error" role="alert">{error}</p>{/if}

    <footer>
      <button type="button" class="button" onclick={onclose}>{t('Cancel')}</button>
      <button class="button main" disabled={saving}>{isNew ? t('Add account') : t('Save changes')}</button>
    </footer>
  </form>
</dialog>

<style>
  dialog {
    width: min(480px, calc(100vw - 32px));
  }

  form {
    display: grid;
    gap: 16px;
  }

  header {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
  }

  /* The letter glows in the color you choose below. */
  .screen {
    display: grid;
    padding: 10px 13px;
    border-radius: 14px;
  }

  .group,
  label {
    display: grid;
    align-content: start;
    gap: 5px;
    font-weight: 500;
  }

  label .field {
    font-weight: 400;
  }

  .pair {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 12px;
  }

  fieldset {
    position: relative;
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px;
    margin: 0;
    padding: 0;
    border: 0;
  }

  legend {
    padding: 0 0 8px;
    font-weight: 500;
  }

  .swatch {
    position: relative;
    display: grid;
    place-items: center;
    width: 32px;
    height: 32px;
  }

  .swatch > * {
    grid-area: 1 / 1;
  }

  input[type='radio'] {
    appearance: none;
    width: 28px;
    height: 28px;
    margin: 0;
    border-radius: 50%;
    background: var(--bead), var(--color);
    box-shadow: 0 2px 4px var(--dusk);
    transition: box-shadow 160ms ease, transform 160ms var(--ease-out);
  }

  input[type='radio']:checked {
    box-shadow: 0 0 0 3px var(--card), 0 0 0 5px var(--color), 0 0 12px 3px var(--color);
  }

  input[type='radio']:active {
    transform: scale(0.94);
  }

  input[type='radio']:focus-visible {
    outline-offset: 5px;
  }

  .swatch svg {
    position: relative; /* above the swatch, which is scaled */
    fill: none;
    stroke: #fff;
    stroke-linejoin: round;
    stroke-width: 1.5;
    opacity: 0;
    pointer-events: none;
    transition: opacity 160ms ease;
  }

  input:checked + svg {
    opacity: 1;
  }

  .tune {
    display: inline-flex;
    align-items: center;
    gap: 8px;
    margin-left: auto;
    padding-left: 8px;
  }

  .tuning,
  .tuning:hover {
    background: var(--well);
    box-shadow: var(--pressed);
  }

  /* A small copy of the knob, turned to the same place. */
  .mini {
    width: 20px;
    height: 20px;
    border-radius: 50%;
    background:
      radial-gradient(circle at 50% 24%, var(--color) 2.3px, transparent 2.8px),
      conic-gradient(from 20deg, #dcdce2, #ffffff 12%, #dcdce2 25%, #aeaeb8 38%, #dcdce2 50%, #ffffff 62%, #dcdce2 75%, #aeaeb8 88%, #dcdce2);
    box-shadow: 0 0 0 1px rgb(0 0 0 / 0.24), 0 2px 3px var(--dusk);
  }

  .title {
    display: flex;
    justify-content: space-between;
  }

  .reason {
    display: block;
    color: var(--alert-text);
    font-weight: 400;
  }

  .key {
    fill: none;
    stroke: var(--quiet);
    stroke-linecap: round;
    stroke-linejoin: round;
    stroke-width: 1.4;
  }

  .hint {
    margin-top: -8px;
    color: var(--quiet);
  }

  .user {
    margin-bottom: 10px;
    color: var(--ink);
  }

  .error {
    color: var(--alert-text);
    user-select: text;
    -webkit-user-select: text;
  }

  footer {
    display: flex;
    justify-content: flex-end;
    gap: 8px;
  }

  @media (max-width: 440px) {
    .pair {
      grid-template-columns: 1fr;
    }
  }
</style>
