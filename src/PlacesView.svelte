<script lang="ts">
  import { api, type Been } from './api'
  import { answer, language, t } from './i18n.svelte'
  import Key from './Key.svelte'
  import { arrive } from './leave'
  import Menu, { openAt, type Choice } from './Menu.svelte'
  import Segments from './Segments.svelte'
  import Stroke from './Stroke.svelte'

  /** Every commit the folder was on, new to old. Also those no branch has any more, so nothing is lost for good. */
  let { path, head, choices, onchoose, onclose }: { path: string; head: string; choices: (place: Been) => Choice[]; onchoose: (place: Been) => void; onclose: () => void } = $props()

  let all = $state.raw<Been[]>()
  let error = $state('')
  let only = $state(false) // those that are lost
  $effect(() => {
    void head
    api.places(path).then((next) => ([all, error] = [next, '']), (e) => (error = answer(String(e))))
  })
  const lost = $derived(all?.filter((p) => p.lost).length ?? 0)
  const shown = $derived(only && lost ? all!.filter((p) => p.lost) : (all ?? []))

  function told({ how, said }: Been) {
    const [, from = '', to = ''] = said.match(/^moving from (\S+) to (\S+)$/) ?? []
    if (how === 'checkout' && to) return t('Went from {from} to {to}', { from: short(from), to: short(to) })
    const names: Record<string, string> = { commit: t('Commit'), amend: t('Changed the last commit'), reset: t('Moved the branch'), rebase: t('Rebased'), merge: t('Merged'), pull: t('Pulled'), 'cherry-pick': t('Cherry-picked'), revert: t('Reverted'), clone: t('Cloned'), am: t('Took in a patch') }
    return names[how] ?? (how || t('Came here'))
  }
  const short = (name: string) => (/^[\da-f]{40,}$/.test(name) ? name.slice(0, 7) : name)
  const day = (at: number) => new Date(at * 1000).toLocaleDateString(language.now, { weekday: 'long', day: 'numeric', month: 'long' })
  const time = (at: number) => new Date(at * 1000).toLocaleTimeString('en-GB', { hour: '2-digit', minute: '2-digit' })
</script>

<div class="places">
  <header>
    <div class="title"><h3>{t('Where you were')}</h3><p>{t('A commit you threw away is still here for some weeks. Make a branch from it to get it back.')}</p></div>
    {#if lost}<Segments label={t('What to show')} options={[{ name: t('All'), value: 'all' }, { name: t('Lost {n}', { n: lost }), value: 'lost' }]} value={only ? 'lost' : 'all'} onpick={(next) => (only = next === 'lost')} />{/if}
    <Key icon="close" label={t('Close')} tone="plain" onclick={onclose} />
  </header>
  <ol {@attach all && arrive}>
    {#each shown as place, i (`${place.at} ${place.id} ${i}`)}
      {#if !i || day(place.at) !== day(shown[i - 1].at)}<li class="day">{day(place.at)}</li>{/if}
      <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
      <li class={['place', { lost: place.lost, here: place.id === head && !i }]} oncontextmenu={(e) => (e.preventDefault(), openAt(e, e.currentTarget))}>
        <time>{time(place.at)}</time><i></i>
        <button class="says" title={place.subject} onclick={() => onchoose(place)}><strong>{place.subject}</strong><span>{told(place)} · {place.id.slice(0, 7)}</span></button>
        {#if place.lost}<b>{t('In no branch')}</b><Key icon="branch" label={t('New branch here')} tone="plain" small onclick={() => choices(place)[0].run()} />{/if}
        <Menu choices={choices(place)} label={t('What to do with {name}', { name: place.subject })} />
      </li>
    {:else}
      {#if error || all}<li class="none"><Stroke name="places" size={26} />{error || t('Nothing here yet.')}</li>{/if}
    {/each}
  </ol>
</div>

<style>
  .places {
    display: flex;
    flex-direction: column;
    gap: 12px;
    height: 100%;
    min-height: 0;
  }

  header {
    display: flex;
    gap: 10px;
    align-items: center;
  }

  .title {
    flex: 1;
    min-width: 0;
  }

  h3 {
    margin: 0;
    font-size: 16px;
    font-weight: 600;
  }

  p {
    color: var(--quiet);
    font-size: 13px;
    line-height: 18px;
    text-wrap: pretty;
  }

  ol {
    flex: 1;
    min-height: 0;
    margin: 0;
    padding: 4px 8px 10px;
    overflow: hidden auto;
    border-radius: 14px;
    background: var(--well);
    box-shadow: var(--well-shadow);
    list-style: none;
  }

  .day {
    padding: 12px 8px 4px;
    font-size: 13px;
    font-weight: 600;
  }

  .place {
    position: relative;
    display: flex;
    gap: 12px;
    align-items: center;
    height: 48px;
    padding: 0 6px 0 8px;
    border-radius: 11px;
  }

  .place:hover {
    background: color-mix(in srgb, var(--ink) 6%, transparent);
  }

  time {
    color: var(--quiet);
    font-size: 12.5px;
    font-variant-numeric: tabular-nums;
  }

  /* One line through all of a day. */
  i {
    position: relative;
    flex-shrink: 0;
    width: 11px;
    height: 11px;
    border-radius: 50%;
    background: var(--bead), var(--ring);
  }

  .place + .place i::before {
    content: '';
    position: absolute;
    bottom: 14px;
    left: 4.5px;
    width: 2px;
    height: 31px;
    background: var(--line);
  }

  .here i {
    background: var(--bead), var(--lamp);
    box-shadow: 0 0 8px var(--lamp);
  }

  .lost i {
    background: var(--bead), var(--alert);
    box-shadow: 0 0 7px var(--alert);
  }

  .says {
    display: grid;
    flex: 1;
    align-content: center;
    min-width: 0;
    height: 100%;
    padding: 0;
    border: 0;
    border-radius: 9px;
    background: none;
    line-height: 19px;
    text-align: left;
  }

  .says > * {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .says strong {
    font-weight: 500;
  }

  .says span,
  .place b {
    color: var(--quiet);
    font-size: 12.5px;
  }

  .place b {
    flex-shrink: 0;
    color: var(--alert-text);
    font-weight: 500;
  }

  .none {
    display: grid;
    gap: 10px;
    place-content: center;
    justify-items: center;
    height: 100%;
    color: var(--quiet);
  }

  /* The choice goes under the words, and the key stays in its corner. */
  @media (max-width: 560px) {
    header {
      flex-wrap: wrap;
    }

    .title {
      flex: 1 1 calc(100% - 60px);
    }

    header > :global(.group) {
      order: 1;
    }

    .place b {
      display: none;
    }
  }
</style>
