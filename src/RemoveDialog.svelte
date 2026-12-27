<script lang="ts">
  import { untrack } from 'svelte'
  import { api, type Account, type Losing, type Repo } from './api'
  import { answer, t } from './i18n.svelte'
  import Letter from './Letter.svelte'
  import Route from './Route.svelte'
  import Sheet from './Sheet.svelte'
  import { play } from './sound.svelte'

  /** How much of a repo goes: its row here, its git, or all of it. The last two ask again. */
  let {
    repo,
    account,
    ondone,
    onclose,
  }: { repo: Repo; account?: Account; ondone: (text: string) => Promise<void>; onclose: () => void } = $props()

  type How = 'list' | 'git' | 'all'
  // The list forgets the repo while this window is still closing.
  const { path, name, remote } = untrack(() => repo)
  const own = untrack(() => account && repo.account !== repo.folder)
  let how = $state<How>('list')
  let sure = $state(false)
  let early = $state(false) // the key is where the last one was, so a double click would press both
  let gone = $state(false)
  let busy = $state(false)
  let error = $state('')
  let losing = $state<Losing>()
  api.losing(path).then((all) => (losing = all), (e) => (error = answer(String(e))))

  const ways = $derived<{ how: How; title: string; text: string; off?: boolean }[]>([
    { how: 'list', title: t('Only take it off the list'), text: own ? t('Its files and git stay. It stops using {label}.', { label: account!.label }) : t('Its files and git stay as they are.') },
    {
      how: 'git',
      title: t('Take git out too'),
      text: losing?.linked ? t('Its git is kept in another repo, so there is none to take out.') : t('Its files stay. The commits and branches on this computer go to the trash.'),
      off: losing?.linked,
    },
    { how: 'all', title: t('Delete the whole folder'), text: t('Everything in it goes to the trash, git and files.') },
  ])
  const lose = $derived(
    !losing
      ? []
      : losing.unknown
        ? [t("Git can't read this repo, so PushAs can't say what you would lose.")]
        : [
            losing.commits && (losing.commits === 1 ? t("1 commit isn't pushed anywhere") : t("{n} commits aren't pushed anywhere", { n: losing.commits.toLocaleString('en') })),
            how === 'all' && losing.changes && (losing.changes === 1 ? t('1 file has changes that are in no commit') : t('{n} files have changes that are in no commit', { n: losing.changes.toLocaleString('en') })),
            losing.stashes && t('Stashes you put away: {n}', { n: losing.stashes }),
            how === 'git' && losing.modules.length && t('Its submodules lose their git too: {names}', { names: losing.modules.join(', ') }),
            how === 'all' && losing.inside.length && t('Other repos in the same folder: {names}', { names: losing.inside.join(', ') }),
          ].filter((line) => typeof line === 'string'),
  )
  const without = $derived(({ list: ['end'], git: ['git', 'end'], all: ['folder', 'git', 'end'] } as const)[how])

  async function onsubmit() {
    if (busy || early || gone) return
    if (how !== 'list' && !sure) {
      play.tap()
      sure = early = true
      setTimeout(() => (early = false), 600)
      return
    }
    busy = true
    error = ''
    try {
      if (how === 'list') await api.removeRepo(path)
      else await api.discard(path, how === 'all')
      gone = true
      play.slide()
      await new Promise((done) => setTimeout(done, 480)) // until it fell off the screen
      await ondone(how === 'list' ? '' : how === 'git' ? t('Git is out of {name}. It is in the trash as {name}.git.', { name }) : t('{name} is in the trash.', { name }))
    } catch (e) {
      error = answer(String(e))
      play.fail()
    }
    busy = false
  }
</script>

<Sheet step={sure ? how : 'choose'} {error} {busy} {onsubmit} {onclose}>
  {#snippet screen()}
    <Route {name} color={account?.color ?? '#74747e'} git="commit" end={t('In the list')} lit {without} falling={gone}>
      <Letter label={name} color="currentColor" size={32} />
    </Route>
  {/snippet}

  {#if !sure}
    <h2 id="sheet-title">{t('Remove {name}', { name })}</h2>
    <div class="ways" role="radiogroup" aria-labelledby="sheet-title">
      {#each ways as way (way.how)}
        <label class={{ on: how === way.how, off: way.off }}>
          <input type="radio" name="how" checked={how === way.how} disabled={way.off} onchange={() => ((how = way.how), play.slide())} />
          <span class="text"><strong>{way.title}</strong><span>{way.text}</span></span>
        </label>
      {/each}
    </div>
  {:else}
    <h2 id="sheet-title">{how === 'git' ? t('Take git out of {name}?', { name }) : t('Delete {name}?', { name })}</h2>
    <p class="path">{path}</p>
    {#if lose.length}
      <ul>{#each lose as line (line)}<li>{line}</li>{/each}</ul>
    {:else if losing}
      <ul class="fine"><li>{remote ? t('Every commit is on {remote}', { remote }) : t('There are no commits in it yet')}</li></ul>
    {/if}
    <p>{how === 'git' ? t('To undo it, take {name}.git out of the trash, put it back in the folder and call it .git.', { name }) : t('You can take it back out of the trash until you empty that.')}</p>
  {/if}

  {#snippet footer()}
    {#if sure}
      <button type="button" class="button" disabled={busy} onclick={() => (play.tap(), (sure = false), (error = ''))}>{t('Back')}</button>
      <button class="button danger" disabled={busy || early}>{t('Move to trash')}</button>
    {:else}
      <button type="button" class="button" disabled={busy} onclick={onclose}>{t('Cancel')}</button>
      <button class="button main" disabled={busy || (how !== 'list' && !losing)}>{how === 'list' ? t('Take it off the list') : t('Next')}</button>
    {/if}
  {/snippet}
</Sheet>

<style>
  .ways {
    display: grid;
    gap: 8px;
    margin-top: 16px;
  }

  label {
    display: flex;
    gap: 14px;
    align-items: center;
    padding: 11px 16px 12px;
    border-radius: 14px;
    background: var(--well);
    box-shadow: var(--well-shadow);
    transition: background-color 180ms ease, box-shadow 180ms ease;
  }

  /* The chosen one comes up as a key, with its light on. */
  .on {
    background: var(--tile) var(--sheen);
    box-shadow: var(--key);
  }

  .off {
    opacity: 0.55;
  }

  label:has(:focus-visible) {
    outline: 2px solid var(--tint);
    outline-offset: 2px;
  }

  input {
    appearance: none;
    flex-shrink: 0;
    width: 12px;
    height: 12px;
    margin: 0;
    border-radius: 50%;
    outline: 0;
    background: var(--ring);
    opacity: 0.5;
    transition: background-color 180ms ease, box-shadow 180ms ease, opacity 180ms ease;
  }

  input:checked {
    background: var(--bead), var(--alert);
    box-shadow: 0 0 9px var(--alert);
    opacity: 1;
  }

  .path {
    overflow-wrap: anywhere;
    font-size: 13px;
  }

  ul {
    --light: var(--alert);
    display: grid;
    gap: 7px;
    margin: 16px 0;
    padding: 13px 16px;
    border-radius: 14px;
    background: var(--alert-well);
    color: var(--alert-text);
    font-weight: 500;
    list-style: none;
  }

  .fine {
    --light: #1fa37a;
    background: var(--well);
    color: var(--ink);
  }

  li {
    position: relative;
    padding-left: 20px;
    overflow-wrap: anywhere;
  }

  li::before {
    content: '';
    position: absolute;
    top: 6px;
    left: 0;
    width: 9px;
    height: 9px;
    border-radius: 50%;
    background: var(--bead), var(--light);
  }
</style>
