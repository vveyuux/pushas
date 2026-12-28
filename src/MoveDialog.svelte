<script lang="ts">
  import { open, save } from '@tauri-apps/plugin-dialog'
  import { api, type Offer } from './api'
  import { accountCount, answer, t } from './i18n.svelte'
  import { leave, show } from './leave'
  import Letter from './Letter.svelte'
  import { play } from './sound.svelte'
  import Stroke from './Stroke.svelte'

  /** Accounts and their folders in a file, to have them on another computer too. */
  let { any, ondone, onclose }: { /** There are accounts to save. */ any: boolean; ondone: (text: string) => void; onclose: () => void } = $props()

  let file = ''
  let offers = $state.raw<Offer[]>()
  let off = $state<Record<number, boolean>>({})
  let busy = $state(false)
  let error = $state('')

  const kinds = [{ name: 'PushAs', extensions: ['json'] }]
  /** What an account would bring that isn't here. */
  const brings = (offer: Offer) => !offer.twin || offer.dirs.some((dir) => !dir.taken)
  const chosen = $derived(offers?.flatMap((offer, i) => (brings(offer) && !off[i] ? [i] : [])) ?? [])
  const fresh = $derived(chosen.filter((i) => !offers![i].twin).length)

  async function attempt(task: () => Promise<void>) {
    if (busy) return
    busy = true
    error = ''
    try {
      await task()
    } catch (e) {
      error = answer(String(e))
      play.fail()
    }
    busy = false
  }
  const put = () => attempt(async () => {
    play.tap()
    const to = await save({ defaultPath: 'pushas-accounts.json', filters: kinds })
    if (!to) return
    await api.saveAccounts(to)
    play.success()
    ondone(t('Saved {name}. On the other computer, open it at the same place.', { name: to.split(/[\\/]/).at(-1)! }))
  })
  const get = () => attempt(async () => {
    play.tap()
    const from = await open({ filters: kinds })
    if (typeof from !== 'string') return
    offers = await api.readAccounts((file = from))
    off = {}
  })
  const take = () => attempt(async () => {
    const n = await api.takeAccounts(file, chosen)
    play.success()
    ondone(n ? t('Added {accounts}. Each has a new key, so connect them next.', { accounts: accountCount(n) }) : t('The folders have their accounts now.'))
  })
</script>

<dialog {@attach show} out:leave|global {onclose} oncancel={(e) => (e.preventDefault(), busy || onclose())} aria-labelledby="move-title">
  <h2 id="move-title">{offers ? t('What is in the file') : t('Accounts on another computer')}</h2>
  <p>{offers ? t('Every account gets a new key of this computer, which you add to its host after that. Folders that are not here yet are made.') : t('A file takes your accounts and their folders along: names, emails and hosts. Your SSH keys stay here, as nobody should have them but you.')}</p>

  {#if offers}
    <ul>
      {#each offers as offer, i (i)}
        {const able = $derived(brings(offer))}
        <li style:--n={i}>
          <button role="switch" aria-checked={able && !off[i]} disabled={!able} onclick={() => ((off[i] = !off[i]), play.flip(!off[i]))}>
            <Letter label={offer.label} color={able && !off[i] ? offer.color : 'var(--ring)'} size={32} />
            <span class="text">
              <strong>{offer.label}</strong>
              <span>{offer.email} · {offer.host}</span>
              {#if offer.twin}<em>{able ? t('Is here already, so it only gets its folders') : t('Is here already')}</em>{/if}
              {#each offer.dirs as dir (dir.path)}
                <span class={['dir', { taken: dir.taken }]}><Stroke name="folder" size={15} /><span>{dir.path}</span>{#if dir.taken}<small>{t('has {label}', { label: dir.taken })}</small>{:else if !dir.there}<small>{t('new')}</small>{/if}</span>
              {/each}
            </span>
            <i class="check" aria-hidden="true"><svg viewBox="0 0 16 16" width="14" height="14"><path d="M3.5 8.5l3 3 6-7" /></svg></i>
          </button>
        </li>
      {/each}
    </ul>
  {:else}
    <div class="ways">
      <button disabled={busy || !any} onclick={put}><Stroke name="push" size={30} /><strong>{t('Save to a file')}</strong><span>{t('On this computer')}</span></button>
      <button disabled={busy} onclick={get}><Stroke name="pull" size={30} /><strong>{t('Open a file')}</strong><span>{t('On the other one')}</span></button>
    </div>
  {/if}

  {#if error}<p class="error" role="alert">{error}</p>{/if}
  <footer>
    <button class="button" disabled={busy} onclick={onclose}>{t('Cancel')}</button>
    {#if offers}<button class="button main" disabled={busy || !chosen.length} onclick={take}>{fresh || !chosen.length ? t('Add {accounts}', { accounts: accountCount(fresh) }) : t('Set the folders')}</button>{/if}
  </footer>
</dialog>

<style>
  dialog {
    width: min(500px, calc(100vw - 24px));
    max-height: calc(100vh - 32px);
  }

  dialog[open] {
    display: flex;
    flex-direction: column;
    gap: 16px;
  }

  p {
    color: var(--quiet);
    text-wrap: pretty;
  }

  h2 + p {
    margin-top: -9px;
  }

  .ways {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 12px;
  }

  .ways button {
    display: grid;
    gap: 2px;
    justify-items: center;
    padding: 24px 12px 20px;
    border: 0;
    border-radius: 17px;
    background: var(--tile) var(--sheen);
    box-shadow: var(--key);
    transition: background-color 140ms ease, box-shadow 140ms ease, transform 140ms var(--ease-out);
  }

  .ways button:hover:enabled {
    background-color: var(--tile-hover);
  }

  .ways button:active:enabled {
    box-shadow: var(--pressed);
    transform: translateY(1px);
  }

  .ways button:disabled {
    opacity: 0.5;
  }

  .ways strong {
    margin-top: 10px;
    font-weight: 500;
  }

  .ways span,
  .text > span,
  small,
  em {
    color: var(--quiet);
    font-size: 13px;
    font-style: normal;
  }

  .ways :global(.moves) {
    transition: transform 260ms var(--ease-out);
  }

  ul {
    display: grid;
    align-content: start;
    gap: 10px;
    min-height: 0;
    margin: 0 -8px;
    padding: 3px 8px 8px;
    overflow: hidden auto;
    list-style: none;
  }

  li button {
    display: flex;
    gap: 14px;
    align-items: start;
    width: 100%;
    padding: 12px 14px;
    border: 0;
    border-radius: 15px;
    background: var(--well);
    box-shadow: var(--well-shadow);
    text-align: left;
    transition: background-color 160ms ease, box-shadow 160ms ease;
  }

  li button[aria-checked='true'] {
    background: var(--tile) var(--sheen);
    box-shadow: var(--key);
  }

  li button:active:enabled {
    box-shadow: var(--pressed);
  }

  .text {
    display: grid;
    flex: 1;
    min-width: 0;
  }

  .text strong {
    font-weight: 500;
  }

  .text strong,
  .text > span {
    overflow-wrap: anywhere;
  }

  .text .dir {
    display: flex;
    gap: 7px;
    align-items: center;
    margin-top: 5px;
    color: var(--ink);
  }

  .dir > span {
    min-width: 0;
  }

  .dir small {
    flex-shrink: 0;
  }

  .taken > span {
    opacity: 0.6;
  }

  .check {
    display: grid;
    flex-shrink: 0;
    place-items: center;
    width: 24px;
    height: 24px;
    margin-top: 4px;
    border-radius: 50%;
    background: var(--ink) var(--gloss);
    box-shadow: var(--inked);
    color: var(--on-ink);
    opacity: 0;
    transform: scale(0.4);
    transition: opacity 120ms ease, transform 240ms cubic-bezier(0.34, 1.6, 0.5, 1);
  }

  [aria-checked='true'] .check {
    opacity: 1;
    transform: none;
  }

  .check path {
    fill: none;
    stroke: currentColor;
    stroke-linecap: round;
    stroke-linejoin: round;
    stroke-width: 1.9;
  }

  .error {
    color: var(--alert-text);
    overflow-wrap: anywhere;
  }

  footer {
    display: flex;
    gap: 8px;
    justify-content: flex-end;
  }

  @media (prefers-reduced-motion: no-preference) {
    .ways button:first-child:hover:enabled :global(.moves) {
      transform: translateY(-1.5px);
    }

    .ways button:last-child:hover:enabled :global(.moves) {
      transform: translateY(1.5px);
    }

    li {
      animation: arrive 260ms var(--ease-out) calc(var(--n) * 40ms) backwards;
    }
  }

  @keyframes arrive {
    from {
      opacity: 0;
      transform: scale(0.96);
    }
  }
</style>
