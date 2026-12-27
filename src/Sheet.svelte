<script lang="ts">
  import type { Snippet } from 'svelte'
  import { prefersReducedMotion } from 'svelte/motion'
  import Above from './Above.svelte'
  import type { Act } from './api'
  import { leave } from './leave'

  /** A window with a screen on top and one step at a time under it. It grows and shrinks to fit the step. */
  let {
    step,
    error,
    act,
    busy,
    screen,
    children,
    footer,
    onsubmit,
    onclose,
  }: {
    step: string
    error: string
    /** What to press when that error has a way out. */
    act?: Act
    /** It can't be closed while something is on its way. */
    busy: boolean
    screen: Snippet
    /** Has an h2 with the id `sheet-title`. */
    children: Snippet
    footer: Snippet
    onsubmit: () => void
    onclose: () => void
  } = $props()

  let tall = $state(0)
  let dialog: HTMLDialogElement

  // In a small window it comes in out of sight. By then the window has grown.
  $effect(() => {
    if (!error) return
    const timer = setTimeout(() => dialog.scrollTo({ top: dialog.scrollHeight, behavior: prefersReducedMotion.current ? 'auto' : 'smooth' }), 340)
    return () => clearTimeout(timer)
  })
</script>

<dialog
  bind:this={dialog}
  {@attach (node) => node.showModal()}
  out:leave|global
  {onclose}
  oncancel={(e) => (e.preventDefault(), busy || onclose())}
  aria-labelledby="sheet-title"
>
  {@render screen()}
  <!-- The buttons are under what grows, so they ride along with it. -->
  <form onsubmit={(e) => (e.preventDefault(), onsubmit())}>
    <div class="grow" style:height={tall ? `${tall}px` : null}>
      <div class="all" bind:offsetHeight={tall}>
        {#key step}
          <div class="body">{@render children()}</div>
        {/key}
        {#if error}
          <div class="error" role="alert">
            <p>{error}</p>
            {#if act}<button type="button" class="button" disabled={busy} onclick={act.run}>{act.label}</button>{/if}
          </div>
        {/if}
      </div>
    </div>
    <footer>{@render footer()}</footer>
  </form>
  <Above />
</dialog>

<style>
  dialog {
    width: min(560px, calc(100vw - 24px));
    max-height: calc(100vh - 32px);
    padding: 12px;
  }

  .grow {
    overflow: hidden;
    transition: height 320ms var(--ease-out);
  }

  .all {
    padding: 20px 12px 24px;
  }

  .body > :global(*) {
    animation: arrive 320ms var(--ease-out) backwards;
  }

  .body > :global(:nth-child(2)) {
    animation-delay: 40ms;
  }

  .body > :global(:nth-child(3)) {
    animation-delay: 80ms;
  }

  .body > :global(:nth-child(n + 4)) {
    animation-delay: 120ms;
  }

  .body :global {
    h2 {
      overflow-wrap: anywhere;
    }

    p,
    .text span {
      color: var(--quiet);
    }

    h2 + p {
      margin-top: 6px;
    }

    .row {
      display: flex;
      gap: 16px;
      align-items: center;
      margin-top: 18px;
    }

    .text {
      display: grid;
      flex: 1;
      gap: 2px;
      min-width: 0;
    }

    .text strong {
      font-weight: 500;
    }

    .text span {
      font-size: 13px;
    }
  }

  .error {
    display: grid;
    gap: 10px;
    justify-items: start;
    margin-top: 16px;
    animation: arrive 320ms var(--ease-out);
  }

  .error p {
    color: var(--alert-text);
    overflow-wrap: anywhere;
    white-space: pre-line;
    user-select: text;
    -webkit-user-select: text;
  }

  footer {
    display: flex;
    gap: 8px;
    justify-content: flex-end;
    padding: 0 12px 12px;
  }

  @keyframes arrive {
    from {
      opacity: 0;
      transform: translateY(8px);
    }
  }

  @media (max-width: 500px) {
    .body :global(.row) {
      --tag-width: 150px;
      gap: 12px;
    }
  }

  @media (prefers-reduced-motion: reduce) {
    .body > :global(*),
    .error {
      animation: none;
    }

    .grow {
      transition: none;
    }
  }
</style>
