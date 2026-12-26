<script lang="ts">
  import { revealItemInDir } from '@tauri-apps/plugin-opener'
  import type { Account, Repo } from './api'
  import { follow } from './follow'
  import { help } from './help'
  import { answer, language, setLanguage, t } from './i18n.svelte'
  import { leave } from './leave'
  import Segments from './Segments.svelte'
  import { play } from './sound.svelte'

  let {
    accounts,
    repos,
    email,
    dir,
    onclose,
  }: { accounts: Account[]; repos: Repo[]; email: string; dir: string; onclose: () => void } = $props()

  /** One line of the picture: what flows where. No color means PushAs doesn't set it. */
  type Lane = { from: string; to: string; note?: string; color?: string }

  let at = $state(0)
  let error = $state('')

  // Their own accounts and repos make the best example.
  const all = $derived(
    accounts.length ? accounts : [{ id: '', label: 'Work', email: 'you@work.com', color: '#3d6df2', key: 'id_ed25519', username: 'you', host: 'github.com' }],
  )
  const first = $derived(all[0])
  const second = $derived(all[1] ?? first)
  const file = (path: string) => path.split(/[\\/]/).pop()!
  const to = (account: typeof first, note = account.email) => ({ to: account.label, note, color: account.color })
  const usual = $derived({ to: email || t('No email yet'), note: t("This computer's default") })
  const alert = 'var(--alert)'

  const pictures = $derived<Record<string, Lane[]>>({
    start: [
      { from: t('Account'), to: t('Repo'), note: t('You choose it once'), color: first.color },
      { from: t('Repo'), to: first.host, note: t('Every push after that'), color: first.color },
    ],
    commits: [
      ...all.slice(0, 2).map((a) => ({ from: repos.find((r) => r.account === a.id)?.name ?? t('A repo with {label}', { label: a.label }), ...to(a) })),
      { from: t('Any other repo'), ...usual },
    ],
    auto: [
      { from: '~/work', ...to(first, t('Every repo in it')) },
      { from: '~/personal', ...to(second, t('Every repo in it')) },
      { from: t('No account'), to: t('Git refuses to commit'), note: t('If you turn that on'), color: alert },
    ],
    agents: [
      { from: t('Terminal'), ...to(first) },
      { from: t('Editor'), ...to(first) },
      { from: t('AI agent'), ...to(first) },
    ],
    email: [
      { from: t('SSH key'), to: first.username ?? t('Your username on the host'), note: t('Who pushes'), color: first.color },
      { from: t('Email'), to: first.email, note: t('Whose name is on the commit'), color: first.color },
    ],
    keys: all.slice(0, 3).map((a) => ({ from: file(a.key), ...to(a) })),
    orange: [
      { from: t('Right account'), ...to(first) },
      { from: t('Wrong account'), to: t('Orange'), note: t('Worth a look'), color: alert },
    ],
    graph: [
      { from: t('One color'), to: t('One branch'), note: t('Current branch first'), color: first.color },
      { from: t('Full dot'), to: t('Your commit'), color: first.color },
      { from: t('Ring'), to: t("A teammate's commit") },
    ],
    submodules: [
      { from: t('Main repo'), ...to(first) },
      { from: t('Submodule'), ...to(second, t('Chosen on its own')) },
      { from: t('Worktree'), ...to(first, t('Same as its repo')) },
    ],
    clone: [
      { from: t('New clone'), ...usual },
      { from: t('In a folder with an account'), ...to(first) },
    ],
    gh: [
      { from: 'git push', ...to(first) },
      { from: 'gh pr create', to: t('Signed in to gh'), note: t('The same in every repo') },
    ],
    fix: [
      { from: t('Not pushed yet'), ...to(first, t('With one click in the git graph')) },
      { from: t('Already pushed'), to: t('Stay as they are') },
    ],
    trouble: [
      { from: t('Permission denied'), to: t('Key not on the host yet'), color: alert },
      { from: t('No answer'), to: t('Stops after 20 seconds'), color: alert },
    ],
    look: [
      { from: t('Appearance'), to: t('App icon'), note: t('Background'), color: first.color },
      { from: t('Sound'), to: t('Volume'), note: t('Sound style'), color: second.color },
    ],
    storage: [
      { from: t('Dependencies and builds'), to: t('Can be made again'), color: first.color },
      { from: t('Git history'), to: t('Only on this computer until you push'), color: second.color },
    ],
    update: [{ from: 'GitHub', to: 'PushAs', note: t("When there's a newer one"), color: first.color }],
    data: [
      { from: t('Accounts and list'), to: t('Settings folder'), color: first.color },
      { from: t("A repo's account"), to: t('Its git config'), color: first.color },
      { from: t('Keys'), to: t('.ssh folder'), color: first.color },
    ],
  })
  const topics = $derived(help[language.now])
  const topic = $derived(topics[at])

  function pick(index: number) {
    if (index === at) return
    at = index
    error = ''
    play.tick(index)
  }

  function onkeydown(event: KeyboardEvent & { currentTarget: HTMLElement }) {
    const step = { ArrowDown: 1, ArrowRight: 1, ArrowUp: -1, ArrowLeft: -1 }[event.key]
    if (!step) return
    event.preventDefault()
    pick((at + step + topics.length) % topics.length)
    event.currentTarget.querySelectorAll('button')[at].focus()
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
        <button class={{ on: i === at }} aria-current={i === at} tabindex={i === at ? 0 : -1} onclick={() => pick(i)} {@attach reveal(i === at)}>
          {option.name}
        </button>
      {/each}
    </nav>
  </div>

  <div class="page">
    <div class="stage screen">
      {#key topic}
        <ul>
          {#each pictures[topic.id] as lane, i (i)}
            <li style:--n={i} style:--color={lane.color ?? 'var(--quiet)'}>
              <strong title={lane.from}>{lane.from}</strong>
              <span class="track" aria-label={t('goes to')} role="img"><i></i></span>
              <span class="end"><strong title={lane.to}>{lane.to}</strong>{#if lane.note}<span class="note">{lane.note}</span>{/if}</span>
            </li>
          {/each}
        </ul>
      {/key}
    </div>

    <div class="answer" aria-live="polite">
      {#key topic}
        <h3>{topic.name}</h3>
        {#each topic.text as line, i (i)}
          <p style:--n={i + 1}>
            {#each line.split('`') as part, n (n)}{#if n % 2}<code>{part}</code>{:else}{part}{/if}{/each}
          </p>
        {/each}
        {#if topic.id === 'data'}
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
    height: min(580px, calc(100vh - 32px));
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
    display: grid;
    flex-shrink: 0;
    align-items: center;
    height: 200px;
    margin: 14px 14px 0;
    padding: 0 20px;
    border-radius: 14px;
  }

  ul {
    display: grid;
    gap: 14px;
    margin: 0;
    padding: 0;
    list-style: none;
  }

  li {
    display: grid;
    grid-template-columns: minmax(0, 1.25fr) minmax(0, 0.8fr) minmax(0, 1.35fr);
    gap: 16px;
    align-items: center;
    min-height: 42px;
    animation: arrive 340ms var(--ease-out) calc(var(--n) * 70ms) backwards;
  }

  li > strong {
    text-align: right;
  }

  strong {
    display: -webkit-box;
    overflow: hidden;
    font-weight: 600;
    line-height: 1.3;
    overflow-wrap: anywhere;
    text-wrap: balance;
    -webkit-box-orient: vertical;
    -webkit-line-clamp: 2;
    line-clamp: 2;
  }

  .note {
    display: block;
    overflow: hidden;
    color: var(--quiet);
    text-overflow: ellipsis;
    white-space: nowrap;
    font-size: 13px;
  }

  /* Dots light up along the way, from left to right. */
  .track {
    position: relative;
    height: 27px;
    overflow: hidden;
    background: radial-gradient(circle, color-mix(in srgb, var(--ink) 18%, transparent) 1.1px, transparent 1.6px) 0 0 / 9px 9px;
  }

  /* The light moves and the dots in it move back as far, so they stay in place. Only transforms, or it paints all the time. */
  .track i {
    position: absolute;
    inset: 0 45% 0 0;
    overflow: hidden;
    -webkit-mask-image: linear-gradient(90deg, transparent, #000 60%, #000 78%, transparent);
    mask-image: linear-gradient(90deg, transparent, #000 60%, #000 78%, transparent);
    animation: flow 1900ms linear calc(var(--n) * 260ms) infinite backwards;
  }

  .track i::after {
    content: '';
    display: block;
    width: calc(100% / 0.55);
    height: 100%;
    background: radial-gradient(circle, var(--color) 3px, transparent 3.5px) 0 0 / 9px 9px;
    animation: stay 1900ms linear calc(var(--n) * 260ms) infinite backwards;
  }

  .answer {
    display: flex;
    flex: 1;
    flex-direction: column;
    gap: 10px;
    align-items: flex-start;
    min-height: 0;
    padding: 20px 24px 12px;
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

  @keyframes flow {
    from {
      transform: translateX(-100%);
    }

    to {
      transform: translateX(182%);
    }
  }

  @keyframes stay {
    from {
      transform: translateX(55%);
    }

    to {
      transform: translateX(-100.1%);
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

    ul {
      gap: 8px;
    }

    li {
      grid-template-columns: minmax(0, 1fr) 54px minmax(0, 1.3fr);
      gap: 10px;
    }

    .answer {
      padding: 16px 18px 10px;
    }

    footer {
      padding: 8px 16px 16px;
    }
  }

  @media (prefers-reduced-motion: reduce) {
    li,
    .answer > *,
    .track i,
    .track i::after {
      animation: none;
    }

    .track i {
      inset: 0;
      mask: none;
      -webkit-mask: none;
    }

    .marker {
      transition: none;
    }
  }
</style>
