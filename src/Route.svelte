<script lang="ts">
  import type { Snippet } from 'svelte'
  import Folder, { shades } from './Folder.svelte'
  import Letter from './Letter.svelte'

  /** The way of a project from its folder to git and on, as lights on a screen. What it doesn't have is dark. */
  let {
    name,
    papers = [name],
    color,
    open = false,
    git,
    end,
    lit,
    without = [],
    falling = false,
    back = false,
    way,
    share,
    children,
  }: {
    name: string
    papers?: string[]
    color: string
    open?: boolean
    /** `on` is git without a commit yet. */
    git: 'off' | 'on' | 'commit'
    /** What is at the end, and whether the lights got there. */
    end: string
    lit: boolean
    /** What is on its way out, and falls off the screen when it goes. */
    without?: readonly ('folder' | 'git' | 'end')[]
    falling?: boolean
    /** The lights come from the end to the folder. */
    back?: boolean
    /** Which of the two trails are lit, when that isn't the same as what they lead to. */
    way?: [boolean, boolean]
    /** Percent of a clone, in dots where git is. */
    share?: number
    children: Snippet
  } = $props()

  const out = (part: 'folder' | 'git' | 'end') => without.includes(part) && (falling ? 'out fall' : 'out')
</script>

{#snippet trail(on: boolean)}
  <span class={['trail', { on }]}>{#each { length: 7 }, n}<i style:--n={back ? 6 - n : n}></i>{/each}</span>
{/snippet}

<div class={['stage screen', { unlisted: without.includes('end') }]} aria-hidden="true" style:--color={color}>
  <div class={['folder', out('folder')]}>
    <Folder papers={shades(papers.length ? papers : [name], color)} {open}>
      <strong>{name}</strong>
    </Folder>
  </div>
  {@render trail(way ? way[0] : git !== 'off' && !without.includes('git'))}
  <div class={['stop', out('git')]}>
    <span class={['socket', { on: git !== 'off' }]}>
      {#if share !== undefined}<span class="share">{#each `${share}` as digit, i (i)}<Letter label={digit} color="var(--color)" size={share > 99 ? 15 : 20} />{/each}</span>
      {:else if git === 'commit'}<i class="commit"></i>{/if}
    </span>
    <span>Git</span>
  </div>
  {@render trail(way ? way[1] : lit && !without.includes('end'))}
  <div class={['stop', out('end')]}>
    <span class={['host', { on: lit }]}>{@render children()}</span>
    <span>{end}</span>
  </div>
</div>

<style>
  .stage {
    /* Dark in both themes. */
    --sheen: linear-gradient(rgb(255 255 255 / 0.1), transparent 60%, rgb(0 0 0 / 0.16));
    --gloss: linear-gradient(rgb(255 255 255 / 0.3), transparent 55%, rgb(0 0 0 / 0.2));
    --shine: rgb(255 255 255 / 0.1);
    display: flex;
    gap: 14px;
    align-items: center;
    height: 186px;
    padding: 0 26px 0 24px;
    overflow: hidden;
    border-radius: 14px;
  }

  .folder {
    --lift: 16px;
    --paper: 92px;
    --back: color-mix(in oklab, var(--color) 34%, #26262b);
    --glass: color-mix(in oklab, var(--color) 40%, rgb(38 38 43 / 0.78));
    flex-shrink: 0;
    width: 168px;
    height: 128px;
    pointer-events: none;
    animation: arrive 420ms var(--ease-out) backwards;
  }

  .folder strong {
    position: absolute;
    right: 14px;
    bottom: 11px;
    left: 14px;
    overflow: hidden;
    font-weight: 600;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  /* A light runs along it, and each dot stays on behind it. */
  .trail {
    display: flex;
    flex: 1;
    justify-content: space-between;
    min-width: 0;
    margin-bottom: 26px;
  }

  .trail i,
  .commit {
    border-radius: 50%;
    background: var(--bead), var(--color);
  }

  .trail i {
    flex-shrink: 0;
    width: 8px;
    height: 8px;
    background: var(--unlit);
    transform: scale(0.6);
  }

  .trail.on i {
    background: var(--bead), var(--color);
    transform: none;
    animation: run 420ms var(--ease-out) calc(var(--n) * 55ms) backwards;
  }

  .stop {
    display: grid;
    gap: 8px;
    justify-items: center;
    min-width: 58px;
    color: var(--quiet);
    font-size: 13px;
    font-weight: 500;
    line-height: 18px;
  }

  .socket,
  .host {
    display: grid;
    place-items: center;
    width: 54px;
    height: 54px;
    background: rgb(255 255 255 / 0.05);
    box-shadow: inset 0 2px 6px rgb(0 0 0 / 0.5), inset 0 0 0 1px rgb(255 255 255 / 0.07);
  }

  .socket {
    border-radius: 50%;
    transition: box-shadow 300ms ease 380ms;
  }

  .socket.on {
    box-shadow: inset 0 2px 6px rgb(0 0 0 / 0.5), inset 0 0 0 2px var(--color);
  }

  .commit {
    width: 32px;
    height: 32px;
    box-shadow: 0 0 18px -2px var(--color);
    animation: land 620ms 400ms backwards;
  }

  .share {
    --unlit: transparent;
    display: flex;
    gap: 3px;
  }

  .host {
    border-radius: 16px;
    color: var(--quiet);
    transition: background-color 260ms ease 420ms, color 260ms ease 420ms, box-shadow 260ms ease 420ms;
  }

  .host.on {
    background: var(--color) var(--gloss);
    box-shadow: inset 0 1px 0 rgb(255 255 255 / 0.34), 0 0 22px -4px var(--color);
    color: #fff;
    animation: pop 460ms var(--ease-out) 420ms backwards;
  }

  /* Off the list there is no paper for it any more: that goes down into the folder, once you saw it. */
  .unlisted .folder :global(.paper) {
    animation: sink 460ms cubic-bezier(0.55, 0, 0.8, 0.4) 620ms both;
  }

  .unlisted .folder :global(.shade) {
    animation: fade 200ms ease 880ms both;
  }

  /* Its light goes out. */
  .folder,
  .stop {
    transition: opacity 260ms ease, filter 260ms ease, transform 260ms var(--ease-out);
  }

  .out {
    opacity: 0.3;
    filter: grayscale(1);
    transform: scale(0.94);
  }

  .fall {
    opacity: 0;
    transform: translateY(120px) rotate(9deg);
    transition: opacity 320ms ease 120ms, transform 440ms cubic-bezier(0.55, 0, 1, 0.6);
  }

  @keyframes arrive {
    from {
      opacity: 0;
      transform: translateY(8px);
    }
  }

  @keyframes sink {
    to {
      opacity: 0;
      transform: translateY(64px);
    }
  }

  @keyframes fade {
    to {
      opacity: 0;
    }
  }

  @keyframes run {
    from {
      background: var(--unlit);
      transform: scale(0.6);
    }

    45% {
      transform: scale(1.7);
    }
  }

  /* Falls in, with the small bounce of the chart. */
  @keyframes land {
    from {
      opacity: 0;
      transform: translateY(-64px);
      animation-timing-function: cubic-bezier(0.55, 0, 1, 0.6);
    }

    20% {
      opacity: 1;
    }

    58% {
      transform: none;
      animation-timing-function: ease-out;
    }

    78% {
      transform: translateY(-9px);
      animation-timing-function: ease-in;
    }
  }

  @keyframes pop {
    from {
      transform: scale(0.86);
    }

    50% {
      transform: scale(1.12);
    }
  }

  @media (max-width: 500px) {
    .stage {
      gap: 6px;
      padding: 0 12px;
    }

    .folder {
      width: 132px; /* narrower, and its tab doesn't fit */
    }

    .trail i:not(:nth-child(3n + 1)) {
      display: none;
    }

    .stop {
      min-width: 42px;
    }

    .socket,
    .host {
      width: 42px;
      height: 42px;
    }
  }

  @media (prefers-reduced-motion: reduce) {
    .unlisted .folder :global(:is(.paper, .shade)) {
      visibility: hidden;
      animation: none;
    }

    .folder,
    .trail.on i,
    .commit,
    .host.on {
      animation: none;
    }

    .folder,
    .stop,
    .socket,
    .host {
      transition: none;
    }

    .out {
      transform: none;
    }
  }
</style>
