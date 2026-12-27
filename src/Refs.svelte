<script lang="ts">
  import type { Refs, Work } from './api'
  import { t } from './i18n.svelte'
  import Key from './Key.svelte'
  import Menu, { type Choice } from './Menu.svelte'
  import { play } from './sound.svelte'
  import Stroke from './Stroke.svelte'
  import type { Stroke as Name } from './strokes'

  export type Thing =
    | { sort: 'branch'; it: Refs['branches'][number] }
    | { sort: 'far'; it: Refs['tags'][number]; remote: string }
    | { sort: 'tag'; it: Refs['tags'][number] }
    | { sort: 'stash'; it: Refs['stashes'][number] }
    | { sort: 'remote'; it: Refs['remotes'][number] }

  /** Everything in a repo that has a name: branches, what is on its remotes, tags and stashes. */
  let {
    refs,
    work,
    chosen,
    busy,
    choices,
    onchoose,
    onswitch,
    onadd,
  }: {
    refs: Refs
    work: Work
    /** The commit or stash that is shown. */
    chosen: string
    busy: boolean
    choices: (thing: Thing) => Choice[]
    onchoose: (thing: Thing) => void
    onswitch: (thing: Thing) => void
    onadd: (what: 'branch' | 'remote' | 'tag' | 'stash') => void
  } = $props()

  const MANY = 60
  let words = $state('')
  let shut = $state<Record<string, boolean>>(JSON.parse(localStorage.getItem('shut') ?? '{}'))
  let whole = $state<Record<string, boolean>>({}) // all of a long list

  const hit = (name: string) => name.toLowerCase().includes(words.trim().toLowerCase())
  const groups = $derived.by(() => {
    const here = refs.branches.toSorted((a, b) => +(b.name === work.branch) - +(a.name === work.branch))
    const some = (key: string, name: string, icon: Name, add: 'branch' | 'remote' | 'tag' | 'stash' | '', tip: string, things: Thing[], head?: Thing) => ({ key, name, icon, add, tip, head, things: things.filter((thing) => hit('name' in thing.it ? thing.it.name : thing.it.message)) })
    return [
      some('branches', t('Branches'), 'branch', 'branch', t('New branch'), here.map((it) => ({ sort: 'branch' as const, it }))),
      ...refs.remotes.map((r) => some(`remote ${r.name}`, r.name, 'remote', '', '', r.branches.map((it) => ({ sort: 'far' as const, it, remote: r.name })), { sort: 'remote', it: r })),
      ...(refs.remotes.length ? [] : [some('remotes', t('Remotes'), 'remote', 'remote', t('Add remote'), [])]),
      some('tags', t('Tags'), 'tag', 'tag', t('New tag'), refs.tags.map((it) => ({ sort: 'tag' as const, it }))),
      some('stashes', t('Stashes'), 'stash', 'stash', t('Stash changes'), refs.stashes.map((it) => ({ sort: 'stash' as const, it }))),
    ]
  })
  const total = $derived(refs.branches.length + refs.tags.length + refs.stashes.length + refs.remotes.reduce((n, r) => n + r.branches.length, 0))

  function fold(key: string) {
    shut[key] = !shut[key]
    play.flip(!shut[key])
    localStorage.setItem('shut', JSON.stringify(shut))
  }

  const name = (thing: Thing) => (thing.sort === 'stash' ? thing.it.message.replace(/^(WIP on|On) [^:]+: /, '') : 'name' in thing.it ? thing.it.name : '')
  const cut = (text: string) => text.lastIndexOf('/') + 1
  /** The menu of a row also opens where people expect it. */
  function menu(event: MouseEvent & { currentTarget: HTMLElement }) {
    event.preventDefault()
    event.currentTarget.querySelector<HTMLElement>('.trigger')?.click()
  }
</script>

<nav aria-label={t('Branches, tags and stashes')}>
  {#if total > 14}
    <input class="field" type="search" placeholder={t('Filter')} aria-label={t('Filter branches, tags and stashes')} bind:value={words} />
  {/if}
  <div class="scroll">
    {#each groups as group (group.key)}
      {const closed = $derived(shut[group.key] && !words)}
      {#if !words || group.things.length}
        <div class="head">
          <button class="fold" aria-expanded={!closed} onclick={() => fold(group.key)}>
            <Stroke name={group.icon} size={17} /><span>{group.name}</span><small>{group.things.length || ''}</small>
          </button>
          {#if group.head}<Menu choices={choices(group.head)} label={t('What to do with {name}', { name: group.name })} />
          {:else if group.add}<Key icon="add" label={group.tip} tone="plain" small disabled={busy} onclick={() => group.add && onadd(group.add)} />{/if}
        </div>
        <div class={['body', { closed }]} inert={closed}>
          <ul>
            {#each whole[group.key] || words ? group.things : group.things.slice(0, MANY) as thing (thing.sort + (thing.sort === 'stash' ? thing.it.id : name(thing)))}
              {const current = $derived(thing.sort === 'branch' && thing.it.name === work.branch)}
              {const label = $derived(name(thing))}
              <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
              <li class={{ current, chosen: 'id' in thing.it && thing.it.id === chosen }} oncontextmenu={menu}>
                <button class="ref" title={thing.sort === 'branch' ? `${label}\n${thing.it.subject}` : label} aria-current={current || undefined} onclick={() => onchoose(thing)} ondblclick={() => onswitch(thing)}>
                  <i></i>
                  <span class="name">{#if thing.sort !== 'stash' && cut(label)}<span>{label.slice(0, cut(label))}</span>{/if}{thing.sort === 'stash' ? label : label.slice(cut(label))}</span>
                  {#if thing.sort === 'branch'}
                    {#if thing.it.ahead}<b>↑{thing.it.ahead}</b>{/if}{#if thing.it.behind}<b>↓{thing.it.behind}</b>{/if}
                    {#if thing.it.gone}<b title={t('Its branch on the host is gone')}>∅</b>{/if}
                  {/if}
                </button>
                <Menu choices={choices(thing)} label={t('What to do with {name}', { name: label })} />
              </li>
            {/each}
            {#if !words && !whole[group.key] && group.things.length > MANY}<li><button class="ref rest" onclick={() => (play.tap(), (whole[group.key] = true))}>{t('{n} more', { n: group.things.length - MANY })}</button></li>{/if}
          </ul>
        </div>
      {/if}
    {/each}
  </div>
</nav>

<style>
  nav {
    display: flex;
    flex-direction: column;
    gap: 10px;
    height: 100%;
    min-width: 0;
  }

  .field {
    flex-shrink: 0;
    padding-block: 6px;
    border-radius: 999px;
  }

  .scroll {
    flex: 1;
    min-height: 0;
    margin: -4px -6px 0;
    padding: 4px 6px 8px;
    overflow: hidden auto;
  }

  .head {
    display: flex;
    align-items: center;
    height: 34px;
  }

  .fold {
    display: flex;
    flex: 1;
    gap: 8px;
    align-items: center;
    min-width: 0;
    height: 30px;
    padding: 0 6px;
    border: 0;
    border-radius: 9px;
    background: none;
    font-size: 13px;
    font-weight: 600;
    text-align: left;
  }

  .fold span,
  .name {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .fold :global(svg) {
    color: var(--quiet);
  }

  small {
    color: var(--quiet);
    font-size: 12.5px;
    font-variant-numeric: tabular-nums;
    font-weight: 400;
  }

  /* Folds as a drawer does, without measuring it. */
  .body {
    display: grid;
    grid-template-rows: 1fr;
    transition: grid-template-rows 260ms var(--ease-out), opacity 200ms ease;
  }

  .closed {
    grid-template-rows: 0fr;
    opacity: 0;
  }

  ul {
    min-height: 0;
    margin: 0;
    padding: 0;
    overflow: hidden;
    list-style: none;
  }

  li {
    display: flex;
    align-items: center;
    height: 30px;
    padding-right: 2px;
    border-radius: 9px;
  }

  li:hover {
    background: var(--hover);
  }

  .chosen,
  .chosen:hover {
    background: linear-gradient(90deg, color-mix(in oklab, var(--lamp) 24%, transparent), color-mix(in oklab, var(--lamp) 8%, transparent));
  }

  /* Inside the row, as the list that folds would cut the ring off. */
  .ref,
  li :global(.trigger) {
    outline-offset: -2px;
  }

  .ref {
    display: flex;
    flex: 1;
    gap: 9px;
    align-items: center;
    min-width: 0;
    height: 100%;
    padding: 0 4px 0 11px;
    border: 0;
    border-radius: 9px;
    background: none;
    text-align: left;
  }

  .ref i {
    flex-shrink: 0;
    width: 7px;
    height: 7px;
    border-radius: 50%;
    background: var(--unlit);
  }

  .current i {
    background: var(--lamp);
    box-shadow: var(--led), 0 0 7px var(--lamp);
  }

  .current .name {
    font-weight: 600;
  }

  .name {
    flex: 1;
  }

  .name span {
    color: var(--quiet);
    font-weight: 400;
  }

  .ref b {
    color: var(--quiet);
    font-size: 12.5px;
    font-variant-numeric: tabular-nums;
    font-weight: 500;
  }

  .rest {
    color: var(--quiet);
  }

  /* The dots of a row show up when you point at it. */
  li :global(.menu) {
    opacity: 0;
    transition: opacity 120ms ease, background-color 140ms ease, box-shadow 140ms ease;
  }

  li:is(:hover, :focus-within) :global(.menu),
  li :global([aria-expanded='true'] > .menu) {
    opacity: 1;
  }

  @media (prefers-reduced-motion: reduce) {
    .body {
      transition: none;
    }
  }
</style>
