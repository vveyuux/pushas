<script lang="ts">
  import { fade } from 'svelte/transition'
  import type { Tally } from './activity'
  import { linked, type Account, type Repo } from './api'
  import { emailPage, hostName } from './hosts'
  import { answer, commitCount, repoCount, t } from './i18n.svelte'
  import Picker from './Picker.svelte'
  import Recheck from './Recheck.svelte'
  import { records } from './records'
  import Ring from './Ring.svelte'
  import { music } from './sound.svelte'
  import Tag from './Tag.svelte'
  import { mac } from './theme.svelte'
  import Vinyl from './Vinyl.svelte'

  /** Everything you read and press on the opening screen: the welcome, then the setup one step at a time. */
  let {
    top,
    git,
    ongit,
    step,
    again,
    missing,
    verdict,
    all,
    stranger,
    fine,
    onshow,
    onclaim,
    onreviewed,
    onrecheck,
    accounts,
    repos,
    account,
    checking,
    scanning,
    onstart,
    onadd,
    onedit,
    oncopy,
    onopen,
    oncheck,
    onconfirm,
    onfolder,
    onclone,
    onassign,
    onback,
    onnext,
    styling,
    onappearance,
    onmusic,
  }: {
    top: number
    git: '' | 'none' | 'here' // it waits for git to be installed, or just found it
    ongit: () => void
    step: number // 0 without a setup
    again: boolean
    missing: number // repos without an account
    verdict: '' | 'ask' | 'wrong' | 'clean' // about all your commits
    all: Tally
    stranger: { email: string; count: number } | undefined // an email that could be yours
    fine: boolean // nothing else is wrong either
    onshow: (view: 'none' | 'wrong') => void
    onclaim: (email: string, mine: boolean) => void
    onreviewed: (view?: 'wrong') => void
    onrecheck: () => Promise<void>
    accounts: Account[]
    repos: Repo[]
    account: Account | undefined // the one to connect
    checking: boolean
    scanning: boolean
    onstart: () => void
    onadd: () => void
    onedit: (account: Account) => void
    oncopy: (account: Account) => void
    onopen: (account: Account, page?: string) => void
    oncheck: (account: Account) => void
    onconfirm: (account: Account) => void
    onfolder: () => void
    onclone: () => void
    onassign: (repos: Repo[], id: string | null) => void
    onback: () => void
    onnext: () => void
    styling: boolean
    onappearance: () => void
    onmusic: () => void
  } = $props()

  const STEPS = 4
  const welcome = $derived(!step || (step === 1 && !accounts.length))
  const link = $derived(!account || !linked(account) ? 'new' : account.twin ? 'twin' : account.unsure ? 'unsure' : 'done')
  const open = $derived(repos.filter((r) => !r.account && !r.problem))

  // The dark button moves along: copy, open, check.
  let told = $state({ id: '', next: 0 })
  const next = $derived(!account?.public_key ? 2 : told.id === account.id ? told.next : 0)
</script>

{#snippet spot(color: string | undefined)}<i class="spot" style:background={color}></i>{/snippet}

{#key `${git} ${verdict} ${stranger?.email} ${welcome} ${step} ${step === 2 && link + account?.id}`}
  <section class={{ quick: !welcome && !verdict, full: step === 4 && !verdict }} style:top="{top}px" aria-live="polite" out:fade|global={{ duration: 140 }}>
    {#if git === 'none'}
      <h1>{t('PushAs needs git first')}</h1>
      <p>{mac ? t("This Mac doesn't have it yet. Press Get git, then Install in Apple's window. PushAs goes on by itself.") : t("This computer doesn't have it yet. Install it, and PushAs goes on by itself.")}</p>
      <div class="row"><button class="button main" onclick={ongit}>{t('Get git')}</button></div>
    {:else if git}
      <h1>{t('Git is here')}</h1>
    {:else if verdict === 'ask' && stranger}
      <h1>{t('{commits} by {email}', { commits: commitCount(stranger.count), email: stranger.email })}</h1>
      <p>{t('They have your name, but none of your accounts use this email.')}</p>
      <div class="row">
        <button class="button" onclick={() => stranger && onclaim(stranger.email, false)}>{t('Not mine')}</button>
        <button class="button main" onclick={() => stranger && onclaim(stranger.email, true)}>{t('Yes, mine')}</button>
      </div>
    {:else if verdict === 'wrong'}
      <h1>{t('{commits} from the wrong account', { commits: commitCount(all.fix + all.pushed) })}</h1>
      <p>{t('In {repos}, since your very first commit.', { repos: repoCount(Object.keys(all.wrong).length) })}</p>
      <div class="state split">
        {#if all.fix}<span class="bad"><i></i>{t('{n} can be fixed', { n: all.fix.toLocaleString('en') })}</span>{/if}
        {#if all.pushed}<span class="past"><i></i>{t('{n} already pushed', { n: all.pushed.toLocaleString('en') })}</span>{/if}
      </div>
      <div class="row">
        <button class="button" onclick={() => onreviewed()}>{t('Go to your repos')}</button>
        <button class="button main" onclick={() => onreviewed('wrong')}>{t('Show them')}</button>
      </div>
    {:else if verdict === 'clean'}
      <h1>{t('Every commit has the right account')}</h1>
      <p>{t('Checked {commits} in {repos}.', { commits: commitCount(all.commits), repos: repoCount(all.repos) })}</p>
      <div class="row"><button class="button main" onclick={() => onreviewed()}>{t('Go to your repos')}</button></div>
    {:else if welcome}
      <h1>{t('Give every repo its own account')}</h1>
      <p>{t('Git then commits and pushes as that account, from any terminal or editor.')}</p>
      <div class="row"><button class="button main" onclick={onstart}>{again ? t('Go to your repos') : t('Add your first account')}</button></div>
      {#if again && repos.length}
        <div class={['state', { bad: missing || all.fix }]}>
          {#if missing}<button onclick={() => onshow('none')}><i></i>{t('{repos} without an account', { repos: repoCount(missing) })}</button>{/if}
          {#if all.fix}<button onclick={() => onshow('wrong')}><i></i>{t('{commits} to fix', { commits: commitCount(all.fix) })}</button>{/if}
          {#if !missing && !all.fix && fine}<span><i></i>{t('Every repo is in order')}</span>{/if}
          {#if accounts.length}<Recheck {onrecheck} />{/if}
        </div>
      {/if}
    {:else if step === 1}
      <h1>{t('Who do you push as?')}</h1>
      <p>{t('Add an account for each user you push as. Click one to change it.')}</p>
      <div class="row">
        {#each accounts as one (one.id)}
          <button class="button" title={t('Edit {label}', { label: one.label })} onclick={() => onedit(one)}>{@render spot(one.color)}{one.label}</button>
        {/each}
      </div>
      <div class="row">
        <button class="button" onclick={onadd}>{t('Add another account')}</button>
        <button class="button main" onclick={onnext}>{t('Next')}</button>
      </div>
    {:else if step === 2 && account}
      {#if link === 'new'}
        <h1>{t('Connect to {host}', { host: account.host })}</h1>
        <p>{t("Copy the public key, add it to {host}, then check the connection. If it's already there, just check.", { host: account.host })}</p>
        <div class="row">
          {#if account.public_key}
            <button class={['button', { main: next === 0 }]} onclick={() => (oncopy(account), (told = { id: account.id, next: 1 }))}>{t('Copy public key')}</button>
            <button class={['button', { main: next === 1 }]} onclick={() => (onopen(account), (told = { id: account.id, next: 2 }))}>{t('Open {host}', { host: account.host })}</button>
          {/if}
          <button class={['button', { main: next === 2 }]} disabled={checking} onclick={() => oncheck(account)}>{checking ? t('Checking…') : t('Check connection')}</button>
        </div>
      {:else if link === 'twin'}
        <h1>{t('This is the same user')}</h1>
        <p class="doubt">{t('{twin} also pushes as {user}. For a second {host} user, choose a key that belongs to them.', { twin: account.twin!, user: account.username!, host: account.host })}</p>
        <div class="row">
          <button class="button main" onclick={() => onedit(account)}>{t('Edit {label}', { label: account.label })}</button>
          <button class="button" onclick={onnext}>{t('Next')}</button>
        </div>
      {:else if link === 'unsure'}
        <h1>{t('Is this email right?')}</h1>
        <p class="doubt">
          {t("Is {email} on {user}'s {host} account? The connection only proves whose key it is, not whose email. If not, edit the email or choose another key.", {
            email: account.email,
            user: account.username!,
            host: account.host,
          })}
        </p>
        <div class="row">
          <button class="button" onclick={() => onopen(account, emailPage(account.host))}>{t('See emails on {host}', { host: account.host })}</button>
          <button class="button" onclick={() => onedit(account)}>{t('Edit')}</button>
          <button class="button main" onclick={() => onconfirm(account)}>{t('Yes, it is')}</button>
        </div>
      {:else}
        <h1>{t('Connected')}</h1>
        <p>{account.username ? t('Pushes as {user}', { user: account.username }) : t('{host} takes its key', { host: hostName(account.host) })}<br />{t('Commits as {email}', { email: account.email })}</p>
        <div class="row"><button class="button main" onclick={onnext}>{t('Next')}</button></div>
      {/if}
    {:else if step === 3}
      <h1>{t('Which repos are yours?')}</h1>
      <p>{t('Choose the folder you keep code in. PushAs finds the repos inside, and can initialize git in a project that has none.')}</p>
      <div class="row">
        <button class={['button', { main: !repos.length }]} disabled={scanning} onclick={onfolder}>{scanning ? t('Looking…') : t('Add folder')}</button>
        <button class="button" onclick={onclone}>{t('Clone a repo')}</button>
        {#if repos.length}<button class="button main" onclick={onnext}>{t('Next')}</button>{/if}
      </div>
    {:else if step === 4}
      <h1>{t('Choose an account for each repo')}</h1>
      <ul>
        {#each repos as repo (repo.path)}
          <li title={repo.path}>
            <span class="repo">
              <strong>{repo.name}</strong>
              <span class={{ doubt: repo.problem }}>{repo.problem ? answer(repo.problem) : (repo.remote ?? t('No remote yet'))}</span>
            </span>
            <Tag repo={repo.name} {accounts} account={accounts.find((a) => a.id === repo.account)} none={repo.folder ? t('Same as its folder') : undefined} onpick={(id) => onassign([repo], id)} />
          </li>
        {/each}
      </ul>
      <div class="row">
        <button class="button" onclick={onadd}>{t('Add another account')}</button>
        {#if open.length > 1 && accounts.length === 1}
          <button class="button main" onclick={() => onassign(open, accounts[0].id)}>{t('Use {label} for all {n}', { label: accounts[0].label, n: open.length })}</button>
        {:else if open.length > 1}
          <Picker
            options={accounts.map((a) => ({ value: a.id, label: a.label }))}
            value=""
            label={t('Assign the {n} listed repos that have no account', { n: open.length })}
            class="button choice"
            onpick={(id) => onassign(open, id)}
          >
            {#snippet mark(option)}{@render spot(accounts.find((a) => a.id === option.value)?.color)}{/snippet}
            {t('Assign all {n} to', { n: open.length })}
          </Picker>
        {/if}
        <button class={['button', { main: accounts.length > 1 || open.length < 2 }]} onclick={onnext}>{t('Go to your repos')}</button>
      </div>
    {/if}
  </section>
{/key}

<button class="look tune" title={t('Music')} aria-label={t('Music')} onclick={onmusic} out:fade|global={{ duration: 140 }}><Vinyl size={30} record={records.find((r) => r.id === music.track)!} on /></button>
<button class="look" title={t('Appearance')} aria-label={t('Appearance')} onclick={onappearance} out:fade|global={{ duration: 140 }}><Ring size={30} running open={styling} /></button>

{#if step && !verdict}
  <nav aria-label={t('Step {n} of {total}', { n: step, total: STEPS })} out:fade|global={{ duration: 140 }}>
    <button class={['button', { gone: step === 1 }]} disabled={step === 1} onclick={onback}>{t('Back')}</button>
    <span class="steps" aria-hidden="true">{#each { length: STEPS }, i}<i class={{ now: i + 1 === step, past: i + 1 < step }}></i>{/each}</span>
    <button class={['button', { gone: step === STEPS }]} disabled={step === STEPS} onclick={onnext}>{t('Skip')}</button>
  </nav>
{/if}

<style>
  section {
    position: absolute;
    right: 24px;
    left: 24px;
    display: grid;
    justify-items: center;
    gap: 10px;
    text-align: center;
  }

  /* The list takes what is left above the buttons at the bottom. */
  .full {
    bottom: 78px;
    grid-template-rows: auto minmax(0, max-content) auto;
    align-content: start;
  }

  h1 {
    font-size: clamp(24px, 4vw, 34px);
    line-height: 1.15;
    letter-spacing: -0.025em;
    text-wrap: balance;
  }

  h1:lang(th) {
    line-height: 1.4;
  }

  .quick h1 {
    font-size: clamp(21px, 3vw, 28px);
  }

  p {
    max-width: 380px;
    color: var(--quiet);
    font-size: 16px;
    overflow-wrap: anywhere;
    text-wrap: balance;
  }

  .quick p {
    max-width: 440px;
    font-size: 15px;
  }

  p.doubt,
  .repo .doubt {
    color: var(--alert-text);
  }

  .row {
    display: flex;
    flex-wrap: wrap;
    justify-content: center;
    gap: 8px;
    margin-top: 12px;
  }

  .row > :global(.button) {
    display: inline-flex;
    align-items: center;
    gap: 9px;
    padding: 11px 22px;
    font-size: 15px;
  }

  .quick .row > :global(.button) {
    padding: 9px 18px;
  }

  .state {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: center;
    margin-top: 8px;
    color: var(--quiet);
    font-size: 14px;
  }

  .state i {
    display: inline-block;
    --light: light-dark(#1fa37a, #2fbf8b);
    width: 9px;
    height: 9px;
    margin-right: 8px;
    border-radius: 50%;
    background: var(--light);
    box-shadow: var(--led), 0 0 7px var(--light);
  }

  .bad i {
    --light: var(--alert);
  }

  .split {
    gap: 4px 18px;
  }

  .past i {
    --light: var(--ring);
    box-shadow: none;
  }

  .state button {
    padding: 6px 8px;
    border: 0;
    border-radius: 8px;
    background: none;
    color: inherit;
    font: inherit;
  }

  .state:not(.split) > span {
    padding: 6px 8px;
  }

  .state button:hover {
    background: var(--hover);
    color: var(--ink);
  }

  .spot {
    width: 10px;
    height: 10px;
    border-radius: 50%;
    box-shadow: var(--led);
  }

  ul {
    width: min(560px, 100%);
    margin: 6px 0 0;
    padding: 8px;
    overflow-y: auto;
    border-radius: 16px;
    background: var(--well);
    box-shadow: var(--well-shadow);
    list-style: none;
    text-align: left;
  }

  li {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 8px 10px 8px 14px;
    border-radius: 11px;
    content-visibility: auto;
    contain-intrinsic-size: auto 57px;
  }

  li:hover {
    background: var(--hover);
  }

  .repo {
    display: grid;
    flex: 1;
    min-width: 0;
  }

  .repo strong {
    font-size: 15px;
    font-weight: 500;
  }

  .repo > * {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .repo span {
    color: var(--quiet);
  }

  .repo .doubt {
    overflow-wrap: anywhere;
    white-space: normal;
  }

  .look {
    position: absolute;
    top: 12px;
    right: 12px;
    display: grid;
    place-items: center;
    width: 44px;
    height: 44px;
    padding: 0;
    border: 0;
    border-radius: 50%;
    background: none;
    animation: arrive 420ms var(--ease-out) 700ms backwards;
  }

  .tune {
    right: 58px;
  }

  nav {
    position: absolute;
    right: 24px;
    bottom: 24px;
    left: 24px;
    display: grid;
    grid-template-columns: 1fr auto 1fr;
    align-items: center;
    max-width: 560px;
    margin: 0 auto;
    animation: arrive 420ms var(--ease-out) 700ms backwards;
  }

  nav .button {
    justify-self: start;
    color: var(--quiet);
    transition: transform 140ms var(--ease-out), background-color 140ms ease, box-shadow 140ms ease, opacity 200ms ease;
  }

  nav .button:last-child {
    justify-self: end;
  }

  nav .button:hover:not(:disabled) {
    color: var(--ink);
  }

  nav .gone {
    opacity: 0;
  }

  .steps {
    display: flex;
    gap: 8px;
  }

  .steps i {
    width: 9px;
    height: 9px;
    border-radius: 9px;
    background: var(--well);
    box-shadow: var(--well-shadow);
    transition: width 420ms var(--ease-out), background-color 240ms ease, box-shadow 240ms ease;
  }

  .steps .past {
    background: var(--ink);
    box-shadow: var(--led);
  }

  .steps .now {
    width: 30px;
    background: var(--tint);
    box-shadow: var(--led), 0 0 8px var(--tint);
  }

  /* The words settle first, then the text, then the buttons. */
  section > * {
    animation: arrive 420ms var(--ease-out) var(--after, 610ms) backwards;
  }

  section > :nth-child(1) {
    --after: 450ms;
  }

  section > :nth-child(2) {
    --after: 530ms;
  }

  .quick > :nth-child(n) {
    --after: 260ms;
  }

  .quick > :nth-child(1) {
    --after: 120ms;
  }

  .quick > :nth-child(2) {
    --after: 190ms;
  }

  @keyframes arrive {
    from {
      opacity: 0;
      transform: translateY(12px);
    }
  }

  @media (max-width: 440px) {
    li {
      --tag-width: 122px;
    }
  }

  @media (prefers-reduced-motion: reduce) {
    section > *,
    .look,
    nav {
      animation: none;
    }

    .steps i {
      transition: none;
    }
  }
</style>
