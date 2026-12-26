<script lang="ts">
  import { keyOf, tone } from './activity'
  import type { Account, Commits } from './api'

  /** The commits of one repo, a column per day with today on the right, like the big chart. A day shows up to 4, and a wrong one always. */
  let { days = {}, account, accounts }: { days?: Commits[string]; account?: Account; accounts: Account[] } = $props()

  const DAYS = 30
  const ROWS = 4
  const PITCH = 8
  const R = 3

  // One shape per color: a circle for every commit makes a long list slow to put up.
  const shapes = $derived.by(() => {
    const out: Record<string, string> = {}
    const date = new Date()
    date.setHours(12)
    for (let x = DAYS - 1; x >= 0; x--) {
      const day = [date.getFullYear(), date.getMonth() + 1, date.getDate()].map((n) => `${n}`.padStart(2, '0')).join('-')
      const keys = Object.entries(days[day] ?? {}).flatMap(([email, n]) => Array<string>(Math.min(n, ROWS)).fill(keyOf(email, account)))
      keys.sort((a, b) => +(b === 'wrong') - +(a === 'wrong'))
      keys.splice(ROWS)
      keys.reverse().forEach((key, n) => {
        const color = tone(key, accounts)
        out[color] = `${out[color] ?? ''}M${x * PITCH + PITCH / 2 - R} ${(ROWS - n) * PITCH - PITCH / 2}a${R} ${R} 0 1 0 ${2 * R} 0a${R} ${R} 0 1 0 ${-2 * R} 0`
      })
      date.setDate(date.getDate() - 1)
    }
    return Object.entries(out)
  })
</script>

<svg width={DAYS * PITCH} height={ROWS * PITCH} aria-hidden="true">
  {#each shapes as [color, d] (color)}<path {d} fill={color} />{/each}
</svg>

<style>
  svg {
    display: block;
    flex-shrink: 0;
    background: radial-gradient(circle, var(--grid) 1px, transparent 1.5px) 0 0 / 8px 8px;
  }
</style>
