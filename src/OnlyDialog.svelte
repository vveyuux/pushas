<script lang="ts">
  import { untrack } from 'svelte'
  import { api } from './api'
  import { nest } from './folders'
  import { answer, fileCount, t } from './i18n.svelte'
  import Letter from './Letter.svelte'
  import Sheet from './Sheet.svelte'
  import { play } from './sound.svelte'
  import Stroke from './Stroke.svelte'

  /** Which folders of a big repo are on this computer. The others stay in git, and come back when you want them. */
  let { path, only, onset, onclose }: { path: string; /** Those that are here, null for all. */ only: string[] | null; onset: (folders: string[] | null) => void; onclose: () => void } = $props()

  type Node = ReturnType<typeof nest<{ path: string }>>
  let root = $state.raw<Node>()
  let chosen = $state.raw<string[]>([])
  let open = $state<Record<string, boolean>>({})
  let error = $state('')
  const LIGHTS = 32

  untrack(() =>
    api.files(path, 'HEAD').then(
      ({ files }) => {
        root = nest(files.map((path) => ({ path })))
        chosen = only ?? [...root.folders.keys()]
        for (const folder of only ?? []) for (const [i, c] of [...folder].entries()) if (c === '/') open[folder.slice(0, i)] = true
      },
      (e) => (error = answer(String(e))),
    ),
  )

  const sizes = new WeakMap<Node, number>()
  function size(node: Node): number {
    if (!sizes.has(node)) sizes.set(node, node.files.length + [...node.folders.values()].reduce((sum, next) => sum + size(next), 0))
    return sizes.get(node)!
  }
  const over = (folder: string) => chosen.find((one) => folder === one || folder.startsWith(`${one}/`))
  const half = (folder: string) => chosen.some((one) => one.startsWith(`${folder}/`))
  /** Git also keeps the files right beside a folder, and those above it. */
  const here = (node: Node, folder: string): number => (folder && over(folder) ? size(node) : folder && !half(folder) ? 0 : node.files.length + [...node.folders].reduce((sum, [name, next]) => sum + here(next, folder ? `${folder}/${name}` : name), 0))

  const total = $derived(root ? size(root) : 0)
  const count = $derived(root ? here(root, '') : 0)
  const all = $derived(!!root && [...root.folders.keys()].every((name) => over(name)))
  const rows = $derived.by(() => {
    const rows: { folder: string; name: string; depth: number; node: Node }[] = []
    const walk = (node: Node, before: string, depth: number) => {
      for (const [name, next] of [...node.folders].sort(([a], [b]) => (a.toLowerCase() < b.toLowerCase() ? -1 : 1))) {
        rows.push({ folder: before + name, name, depth, node: next })
        if (open[before + name]) walk(next, `${before}${name}/`, depth + 1)
      }
    }
    if (root) walk(root, '', 0)
    return rows
  })

  function toggle(folder: string) {
    const above = over(folder)
    play.file(!above)
    if (!above) return void (chosen = [...chosen.filter((one) => !one.startsWith(`${folder}/`)), folder])
    const next = chosen.filter((one) => one !== above)
    // One goes out of a folder that is here, so all the others in there are chosen one by one.
    let node = above.split('/').reduce((node, name) => node.folders.get(name)!, root!)
    let at = above
    while (at !== folder) {
      const name = folder.slice(at.length + 1).split('/')[0]
      next.push(...[...node.folders.keys()].filter((other) => other !== name).map((other) => `${at}/${other}`))
      node = node.folders.get(name)!
      at += `/${name}`
    }
    chosen = next
  }
</script>

<Sheet step="choose" {error} busy={false} onsubmit={() => (onset(all ? null : chosen), onclose())} {onclose}>
  {#snippet screen()}
    <div class="share screen" aria-hidden="true">
      <span class="digits">{#each count.toLocaleString('en') as digit, i (i)}<Letter label={digit} color="var(--lamp)" size={30} />{/each}</span>
      <span class="of">{t('of {files}', { files: fileCount(total) })}</span>
      <span class="lights">{#each { length: LIGHTS }, i (i)}<i class={{ on: total && i < Math.ceil((count / total) * LIGHTS) }}></i>{/each}</span>
    </div>
  {/snippet}

  <h2 id="sheet-title">{t('Folders on this computer')}</h2>
  <p>{t('The others stay in git and on the host. What you changed or git ignores in them stays here.')}</p>
  <ul>
    {#each rows as { folder, name, depth, node } (folder)}
      {const more = $derived(node.folders.size > 0)}
      <li class={{ off: !over(folder) && !half(folder) }} style:--depth={depth}>
        <button type="button" class={{ open: open[folder] }} disabled={!more} aria-expanded={more ? !!open[folder] : undefined} aria-label={t('What is in {name}', { name })} onclick={() => ((open[folder] = !open[folder]), play.folder(open[folder]))}><i></i></button>
        <label>
          <input type="checkbox" checked={!!over(folder)} indeterminate={!over(folder) && half(folder)} onchange={() => toggle(folder)} />
          <Stroke name="folder" size={18} />
          <strong>{name}</strong>
          <small>{size(node).toLocaleString('en')}</small>
        </label>
      </li>
    {/each}
  </ul>

  {#snippet footer()}
    {#if !all}<button type="button" class="button all" onclick={() => (play.file(true), (chosen = [...root!.folders.keys()]))} disabled={!root}>{t('All folders')}</button>{/if}
    <button type="button" class="button" onclick={() => (play.tap(), onclose())}>{t('Cancel')}</button>
    <button class="button main" disabled={!root || !chosen.length}>{t('Keep these')}</button>
  {/snippet}
</Sheet>

<style>
  .share {
    display: grid;
    grid-template-columns: auto auto;
    gap: 14px 10px;
    align-content: center;
    align-items: end;
    justify-content: center;
    height: 132px;
    border-radius: 14px;
  }

  .digits {
    display: flex;
    gap: 3px;
    justify-content: flex-end;
  }

  .of {
    color: var(--quiet);
    font-size: 13px;
    line-height: 20px;
  }

  .lights {
    display: flex;
    grid-column: 1 / -1;
    gap: 4px;
    justify-content: center;
  }

  .lights i {
    width: 5px;
    height: 13px;
    border-radius: 2px;
    background: var(--unlit);
    transition: background-color 160ms ease, box-shadow 160ms ease;
  }

  .lights .on {
    background: var(--lamp);
    box-shadow: 0 0 6px var(--glow);
  }

  ul {
    max-height: min(300px, calc(100vh - 420px));
    min-height: 120px;
    margin: 16px 0 0;
    padding: 6px;
    overflow: hidden auto;
    border-radius: 14px;
    background: var(--well);
    box-shadow: var(--well-shadow);
    list-style: none;
  }

  li {
    display: flex;
    align-items: center;
    height: 36px;
    padding-left: calc(var(--depth) * 18px);
    border-radius: 10px;
    content-visibility: auto;
  }

  li:hover {
    background: color-mix(in srgb, var(--ink) 6%, transparent);
  }

  li button {
    display: grid;
    flex-shrink: 0;
    place-items: center;
    width: 26px;
    height: 36px;
    padding: 0;
    border: 0;
    background: none;
  }

  li button i {
    width: 6px;
    height: 6px;
    border: solid var(--quiet);
    border-width: 0 1.6px 1.6px 0;
    transform: rotate(-45deg);
    transition: transform 200ms var(--ease-out);
  }

  li .open i {
    transform: rotate(45deg);
  }

  li button:disabled i {
    border-color: transparent;
  }

  label {
    display: flex;
    flex: 1;
    gap: 9px;
    align-items: center;
    min-width: 0;
    height: 100%;
    padding-right: 10px;
  }

  label > :global(svg) {
    flex-shrink: 0;
    color: var(--quiet);
  }

  strong {
    flex: 1;
    overflow: hidden;
    font-weight: 500;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  small {
    color: var(--quiet);
    font-size: 12.5px;
    font-variant-numeric: tabular-nums;
  }

  .off :is(strong, small) {
    opacity: 0.6;
  }

  /* A light that is on, half on or off. */
  input {
    appearance: none;
    flex-shrink: 0;
    width: 14px;
    height: 14px;
    margin: 0;
    border-radius: 50%;
    background: var(--ring);
    opacity: 0.55;
    transition: background-color 140ms ease, box-shadow 140ms ease, opacity 140ms ease;
  }

  input:checked {
    background: var(--bead), var(--lamp);
    box-shadow: 0 0 8px var(--glow);
    opacity: 1;
  }

  input:indeterminate {
    background: linear-gradient(90deg, var(--lamp) 50%, var(--ring) 50%);
    opacity: 1;
  }

  input:focus-visible {
    outline: 2px solid var(--lamp);
    outline-offset: 2px;
  }

  .all {
    margin-right: auto;
  }

  @media (prefers-reduced-motion: reduce) {
    li button i {
      transition: none;
    }
  }
</style>
