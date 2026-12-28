<script lang="ts">
  import type { ResetHow } from './api'
  import { commitCount, fileCount, t } from './i18n.svelte'
  import Sheet from './Sheet.svelte'
  import { play } from './sound.svelte'
  import Ways from './Ways.svelte'

  /** Takes the commits after one back, and asks what becomes of what they changed. The screen shows where that ends up. */
  let {
    subject,
    branch,
    host,
    count,
    pushed,
    files,
    onreset,
    onclose,
  }: { subject: string; branch: string; host: string; count: number; /** How many of them are on the host. */ pushed: number; /** How many have changes in no commit. */ files: number; onreset: (how: ResetHow) => void; onclose: () => void } = $props()

  let how = $state<ResetHow>('mixed')
  const SLOTS = 5
  const dots = $derived(Math.min(count, SLOTS - 1))
  const trays = $derived([
    { name: t('Commits'), lit: 1 },
    { name: t('Staged'), lit: how === 'soft' ? dots : 0 },
    { name: t('Changes'), lit: how === 'mixed' ? dots : 0 },
  ])
  const ways = $derived([
    { value: 'soft' as const, title: 'Soft', text: t('The changes stay, staged for your next commit.') },
    { value: 'mixed' as const, title: 'Mixed', text: t('The changes stay in your files, not staged.') },
    { value: 'hard' as const, title: 'Hard', bad: true, text: files ? t('Your files go back to how they were. To the trash: {files} you changed since the last commit.', { files: fileCount(files) }) : t('Your files go back to how they were.') },
  ])
</script>

<Sheet step="choose" error="" busy={false} onsubmit={() => (onreset(how), onclose())} {onclose}>
  {#snippet screen()}
    <div class={['trays', 'screen', how]} aria-hidden="true">
      {#each trays as tray, i (i)}
        <div class="tray">
          <span class="slots">{#each { length: SLOTS }, slot (slot)}<i class={{ lit: slot < tray.lit, left: !i && slot > 0 && slot <= dots }} style:--n={slot}></i>{/each}</span>
          <b class={{ on: tray.lit }}>{tray.name}</b>
        </div>
      {/each}
    </div>
  {/snippet}

  <h2 id="sheet-title">{t('Reset to “{name}”', { name: subject })}</h2>
  <p>{t('This takes {commits} off {branch}. What happens to the changes in them?', { commits: commitCount(count), branch })}</p>
  <Ways {ways} value={how} onpick={(next) => (how = next)} />
  {#if pushed}<p class="host">{t('Already on {host}: {commits}. They stay there until you force push, and others may have them.', { host, commits: commitCount(pushed) })}</p>{/if}

  {#snippet footer()}
    <button type="button" class="button" onclick={() => (play.tap(), onclose())}>{t('Cancel')}</button>
    <button class={['button', how === 'hard' ? 'danger' : 'main']}>{t('Reset')}</button>
  {/snippet}
</Sheet>

<style>
  .trays {
    display: flex;
    gap: 12px;
    align-items: center;
    justify-content: center;
    height: 132px;
    padding: 0 16px;
    overflow: hidden;
    border-radius: 14px;
  }

  .tray {
    display: grid;
    flex: 0 1 140px;
    gap: 10px;
    justify-items: center;
    min-width: 0;
  }

  .slots {
    display: flex;
    justify-content: space-evenly;
    width: 100%;
    padding: 13px 8px;
    border-radius: 999px;
    background: rgb(0 0 0 / 0.34);
    box-shadow: inset 0 2px 5px rgb(0 0 0 / 0.5), 0 1px 0 rgb(255 255 255 / 0.08);
  }

  i {
    position: relative;
    display: grid;
    place-items: center;
    width: 12px;
    height: 12px;
  }

  /* An empty place, and the light that comes on in it. */
  i::before {
    content: '';
    width: 3px;
    height: 3px;
    border-radius: 50%;
    background: rgb(255 255 255 / 0.2);
  }

  i::after {
    content: '';
    position: absolute;
    inset: 0;
    border-radius: 50%;
    background: var(--bead), var(--tint);
    opacity: 0;
    transform: scale(0.4);
    transition: transform 0s 120ms, opacity 120ms ease;
  }

  .lit::after {
    opacity: 1;
    transform: none;
    transition: transform 240ms var(--ease-out) calc(var(--n) * 28ms), opacity 100ms ease calc(var(--n) * 28ms);
  }

  /* Where one was that comes off. */
  .left::before {
    box-sizing: border-box;
    width: 11px;
    height: 11px;
    border: 1.5px solid var(--tint);
    background: none;
    transition: border-color 160ms ease;
  }

  .hard .left::before {
    border-color: var(--alert);
  }

  b {
    max-width: 100%;
    overflow: hidden;
    color: rgb(255 255 255 / 0.5);
    font-size: 13px;
    font-weight: 500;
    text-overflow: ellipsis;
    white-space: nowrap;
    transition: color 160ms ease;
  }

  .on {
    color: #f1f1f3;
  }

  .host {
    margin-top: 14px;
    font-size: 13px;
  }

  @media (prefers-reduced-motion: reduce) {
    i::after,
    .lit::after {
      transition: opacity 120ms ease;
    }
  }
</style>
