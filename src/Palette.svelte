<script lang="ts" module>
  import type { Choice } from './Menu.svelte'
  /** Something to do or go to. `kind` says what it is, and a repo has a letter in the color of its account. */
  export type Way = Choice & { kind: string; color?: string; /** Other words that find it. */ also?: string }
</script>

<script lang="ts">
  import { find, pieces } from './find'
  import { english, t } from './i18n.svelte'
  import { leave, show } from './leave'
  import Letter from './Letter.svelte'
  import { play } from './sound.svelte'
  import Stroke from './Stroke.svelte'

  /** Everything there is to do, by typing a bit of its name. */
  let {
    ways,
    ask = t('What do you want to do?'),
    label = t('Find a command'),
    rest,
    onclose,
  }: {
    ways: Way[]
    ask?: string
    label?: string
    /** Always there, whatever you type. It gets what you typed. */
    rest?: Omit<Way, 'run'> & { run: (words: string) => void }
    onclose: () => void
  } = $props()

  const id = $props.id()
  const MOST = 80 // shortcut: a repo with more branches than this shows the rest once you type
  let words = $state('')
  let at = $state(0)
  let list = $state<HTMLElement>()

  // It stays as it was while it is open: what a repo has is read again and again, and a row would move away under your finger.
  // svelte-ignore state_referenced_locally
  const all = ways.map((way) => ({ ...way, also: `${way.also ?? ''} ${english(way.label)} ${way.kind === 'PushAs' ? '' : `${way.kind} ${english(way.kind)}`}` })) // or a push finds all of PushAs
  const found = $derived([...find(all, words).slice(0, MOST), ...(rest ? [{ ...rest, run: () => rest.run(words.trim()) }] : [])])

  function move(to: number) {
    if (!found.length) return
    at = (to + found.length) % found.length
    play.tick(at % 11)
    list?.children[at]?.scrollIntoView({ block: 'nearest' })
  }

  let spot = ''
  /** Only when the pointer really moves. A list that scrolls under it says it did too. */
  function point({ screenX, screenY }: PointerEvent, i: number) {
    const now = `${screenX} ${screenY}`
    if (spot && spot !== now) at = i
    spot = now
  }

  function go(way?: Way) {
    if (!way) return play.fail()
    onclose()
    way.run()
  }

  function onkeydown(event: KeyboardEvent) {
    if (event.isComposing) return
    if (event.key === 'ArrowDown') move(at + 1)
    else if (event.key === 'ArrowUp') move(at - 1)
    else if (event.key === 'PageDown') move(Math.min(found.length - 1, at + 8))
    else if (event.key === 'PageUp') move(Math.max(0, at - 8))
    else if (event.key === 'Enter') go(found[at])
    else return
    event.preventDefault()
  }

  play.tap()
</script>

<dialog {@attach show} out:leave|global {onclose} oncancel={(e) => (e.preventDefault(), e.stopPropagation(), onclose())} onclick={(e) => e.target === e.currentTarget && onclose()} aria-label={label}>
  <div class="ask">
    <Stroke name="find" size={22} />
    <!-- svelte-ignore a11y_autofocus -->
    <input
      autofocus
      type="text"
      role="combobox"
      aria-expanded="true"
      aria-controls="{id}-list"
      aria-activedescendant={found.length ? `${id}-${at}` : undefined}
      aria-label={label}
      placeholder={ask}
      autocomplete="off"
      autocapitalize="off"
      spellcheck="false"
      bind:value={() => words, (next) => ((words = next), (at = 0), list?.scrollTo(0, 0))}
      {onkeydown}
    />
    <button class="cap" aria-label={t('Close')} onclick={onclose}>esc</button>
  </div>
  <div class="ways" id="{id}-list" role="listbox" aria-label={t('What there is')} bind:this={list}>
    {#each found as way, i (way)}
      <!-- The field keeps the focus and handles the keys. -->
      <!-- svelte-ignore a11y_click_events_have_key_events -->
      <div id="{id}-{i}" class="way" role="option" tabindex="-1" aria-selected={i === at} onpointermove={(e) => point(e, i)} onclick={() => go(way)}>
        <span class="mark">{#if way.color}<Letter label={way.label} color={way.color} size={22} />{:else}<Stroke name={way.icon} size={19} />{/if}</span>
        <span class="label">{#each pieces(way.label, words) as { part, hit }, n (n)}{#if hit}<b>{part}</b>{:else}{part}{/if}{/each}</span>
        <small>{way.kind}</small>
      </div>
    {:else}
      <div class="none">
        <Letter label="?" color="var(--lamp)" size={48} />
        <p>{t('Nothing here is called “{words}”.', { words: words.trim() })}</p>
      </div>
    {/each}
  </div>
  <footer aria-hidden="true">
    <span><i class="cap">↑</i><i class="cap">↓</i>{t('Choose')}</span>
    <span><i class="cap">↵</i>{t('Do it')}</span>
  </footer>
</dialog>

<style>
  dialog {
    width: min(620px, calc(100vw - 24px));
    height: min(476px, calc(100vh - 32px));
    max-height: none;
    margin-top: max(16px, calc(44vh - 260px));
    padding: 14px 14px 12px;
    overflow: hidden;
  }

  dialog[open] {
    display: flex;
    flex-direction: column;
    gap: 10px;
  }

  .ask {
    position: relative;
    display: flex;
    flex-shrink: 0;
    align-items: center;
    color: var(--lamp);
  }

  .ask > :global(svg) {
    position: absolute;
    left: 14px;
    pointer-events: none;
  }

  input {
    width: 100%;
    height: 50px;
    padding: 0 62px 0 47px;
    border: 0;
    border-radius: 13px;
    background: var(--well);
    box-shadow: var(--well-shadow);
    color: var(--ink);
    font-size: 17px;
  }

  input:focus-visible {
    outline: 0;
    box-shadow: var(--well-shadow), 0 0 0 1.5px var(--lamp), 0 0 18px var(--glow);
  }

  input::placeholder {
    color: var(--quiet);
  }

  .ask .cap {
    position: absolute;
    right: 12px;
  }

  .ways {
    position: relative;
    flex: 1;
    min-height: 0;
    margin: 0 -6px;
    padding: 2px 6px;
    overflow: hidden auto;
    scroll-padding-block: 6px;
  }

  .way {
    position: relative;
    display: flex;
    gap: 12px;
    align-items: center;
    height: 42px;
    padding: 0 12px 0 9px;
    isolation: isolate;
  }

  /* The key under the one you are on. It comes up in place. */
  .way::before {
    content: '';
    position: absolute;
    inset: 2px 0;
    z-index: -1;
    border-radius: 11px;
    background: var(--tile) var(--sheen);
    box-shadow: var(--key);
    opacity: 0;
    transform: scale(0.97, 0.86);
    transition: opacity 90ms ease, transform 160ms var(--ease-out);
  }

  .way[aria-selected='true']::before {
    opacity: 1;
    transform: none;
  }

  .way:active::before {
    box-shadow: var(--pressed);
  }

  .mark {
    display: grid;
    flex-shrink: 0;
    place-items: center;
    width: 26px;
    color: var(--quiet);
    transition: color 120ms ease;
  }

  [aria-selected='true'] .mark {
    color: var(--lamp);
  }

  .label {
    flex: 1;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .label b {
    color: var(--lamp);
    font-weight: 600;
  }

  small {
    flex-shrink: 0;
    max-width: 40%;
    overflow: hidden;
    color: var(--quiet);
    font-size: 13px;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .none {
    display: grid;
    gap: 14px;
    place-content: center;
    justify-items: center;
    height: 100%;
    color: var(--quiet);
    text-align: center;
    overflow-wrap: anywhere;
  }

  footer {
    display: flex;
    flex-shrink: 0;
    gap: 18px;
    justify-content: flex-end;
    padding: 0 6px;
    color: var(--quiet);
    font-size: 13px;
  }

  footer span {
    display: inline-flex;
    gap: 5px;
    align-items: center;
  }

  footer .cap:last-of-type {
    margin-right: 3px;
  }

  @media (max-width: 480px) {
    .ways small {
      max-width: 32%;
    }
  }

  @media (max-height: 420px) {
    footer {
      display: none;
    }
  }

  @media (prefers-reduced-motion: reduce) {
    .way::before {
      transform: none;
    }
  }
</style>
