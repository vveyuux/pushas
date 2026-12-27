<script lang="ts">
  import { getContext, type Snippet } from 'svelte'

  /** What the app says while a window is open. Behind the window nobody could click it. */
  const { toasts, said } = getContext<{ toasts: Snippet<[number]>; said: () => number }>('toasts')
  const since = said()
</script>

{@render toasts(since)}
