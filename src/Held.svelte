<script lang="ts">
  import type { Lock } from './api'
  import { holder } from './i18n.svelte'
  import Stroke from './Stroke.svelte'

  /** The mark on a file that somebody locked. It warns when that isn't you. */
  let { lock }: { lock: Lock } = $props()
</script>

<b class={{ mine: lock.mine }} title={holder(lock)} aria-label={holder(lock)} role="img"><Stroke name="lock" size={15} /></b>

<style>
  b {
    flex-shrink: 0;
    margin-left: auto;
    color: var(--alert-text);
  }

  .mine {
    color: var(--quiet);
  }
</style>
