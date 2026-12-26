<script lang="ts">
  import { untrack } from 'svelte'
  import { SvelteSet } from 'svelte/reactivity'
  import type { Folder as Found } from './api'
  import Folder from './Folder.svelte'
  import { repoCount, t } from './i18n.svelte'
  import { leave } from './leave'
  import { play } from './sound.svelte'

  let { folders, onadd, onclose }: { folders: Found[]; onadd: (paths: string[]) => void; onclose: () => void } = $props()

  const picked = new SvelteSet(untrack(() => folders.map((f) => f.path)))
  const paths = $derived(folders.filter((f) => picked.has(f.path)).flatMap((f) => f.repos.map((r) => r.path)))
  const total = $derived(folders.reduce((n, f) => n + f.repos.length, 0))

  const papers = [
    'linear-gradient(150deg, #ff5fa8, #d3145f)',
    'linear-gradient(150deg, #3b4fe0, #101a86)',
    'linear-gradient(150deg, #ffd65c, #f39a1f)',
    'linear-gradient(150deg, #45d6b5, #0c8a86)',
    'linear-gradient(150deg, #b58cff, #6334d6)',
  ]

  function toggle(path: string) {
    if (!picked.delete(path)) picked.add(path)
    play.flip(picked.has(path))
  }
</script>

<dialog
  {@attach (node) => node.showModal()}
  out:leave|global
  {onclose}
  oncancel={(e) => (e.preventDefault(), onclose())}
  aria-labelledby="folders-title">
  <h2 id="folders-title">{t('Choose what to add')}</h2>
  <p>
    {folders.length === 1
      ? t('Found {repos} in 1 folder.', { repos: repoCount(total) })
      : t('Found {repos} in {n} folders.', { repos: repoCount(total), n: folders.length })}
  </p>

  <div class="grid">
    {#each folders as folder, n (folder.path)}
      <button
        class={['folder', { on: picked.has(folder.path) }]}
        style:--n={Math.min(n, 9)}
        aria-pressed={picked.has(folder.path)}
        aria-label="{folder.name}, {repoCount(folder.repos.length)}"
        title={`${folder.path}\n${folder.repos.map((r) => r.name).join(', ')}`}
        onclick={() => toggle(folder.path)}
      >
        <Folder papers={folder.repos.slice(0, 3).map((repo, depth) => ({ name: repo.name, fill: papers[(n + depth) % papers.length] }))}>
          <span class="info">
            <strong>{folder.name}</strong>
            <span>{repoCount(folder.repos.length)}</span>
          </span>
          <span class="mark">
            <svg viewBox="0 0 16 16" width="16" height="16" aria-hidden="true"><path d={picked.has(folder.path) ? 'M3.5 8.5l3 3 6-7' : 'M8 3v10M3 8h10'} /></svg>
          </span>
        </Folder>
      </button>
    {/each}
  </div>

  <footer>
    <button class="button" onclick={onclose}>{t('Cancel')}</button>
    <button class="button main" disabled={!paths.length} onclick={() => onadd(paths)}>
      {paths.length ? t('Add {repos}', { repos: repoCount(paths.length) }) : t('Choose a folder')}
    </button>
  </footer>
</dialog>

<style>
  dialog {
    width: min(716px, calc(100vw - 24px));
    max-height: calc(100vh - 48px);
    overflow: hidden;
  }

  dialog[open] {
    display: flex;
    flex-direction: column;
  }

  p {
    color: var(--quiet);
  }

  .grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, 204px);
    gap: 26px 24px;
    justify-content: center;
    margin: 0 -24px;
    padding: 36px 16px 28px; /* three folders fit beside a scrollbar */
    overflow-y: auto;
  }

  .folder {
    position: relative;
    width: 204px;
    height: 160px;
    padding: 0;
    border: 0;
    border-radius: 16px;
    background: none;
    color: var(--ink);
    text-align: left;
    animation: arrive 320ms var(--ease-out) calc(var(--n) * 40ms) both;
  }

  .on {
    --glass: color-mix(in srgb, var(--ink) 78%, transparent);
    --shine: rgb(255 255 255 / 0.12);
    --back: color-mix(in srgb, var(--ink) 45%, var(--card));
    color: var(--on-ink);
  }

  .info,
  .mark {
    position: absolute;
  }

  .info {
    display: grid;
    right: 60px;
    bottom: 12px;
    left: 15px;
  }

  .info > * {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .info strong {
    font-size: 15px;
    font-weight: 600;
  }

  .info span {
    font-size: 13px;
    opacity: 0.8;
  }

  .mark {
    display: grid;
    right: 14px;
    bottom: 14px;
    place-items: center;
    width: 34px;
    height: 34px;
    border-radius: 50%;
    background: var(--ink) var(--gloss);
    box-shadow: var(--inked);
    color: var(--on-ink);
    transition: box-shadow 140ms ease, transform 140ms var(--ease-out);
  }

  .on .mark {
    background: var(--card) var(--sheen);
    color: var(--ink);
  }

  .folder:active .mark {
    box-shadow: var(--pressed);
    transform: translateY(1px);
  }

  .mark path {
    fill: none;
    stroke: currentColor;
    stroke-linecap: round;
    stroke-linejoin: round;
    stroke-width: 1.8;
  }

  footer {
    display: flex;
    justify-content: flex-end;
    gap: 8px;
    padding-top: 4px;
  }

  @keyframes arrive {
    from {
      opacity: 0;
      transform: translateY(14px);
    }
  }

  @keyframes appear {
    from {
      opacity: 0;
    }
  }

  @media (prefers-reduced-motion: reduce) {
    .folder {
      animation-name: appear;
    }
  }
</style>
