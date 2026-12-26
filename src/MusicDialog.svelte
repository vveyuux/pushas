<script lang="ts">
  import { prefersReducedMotion } from 'svelte/motion'
  import Deck from './Deck.svelte'
  import { bead } from './gloss'
  import { short, spell } from './glyphs'
  import { t } from './i18n.svelte'
  import { leave } from './leave'
  import { records } from './records'
  import { hear, music, place, play, seek, setOrder, skip, spin } from './sound.svelte'
  import { setFollow, style } from './theme.svelte'
  import Vinyl from './Vinyl.svelte'

  let { onclose }: { onclose: () => void } = $props()

  const now = $derived(records.find((r) => r.id === music.track)!)

  let at = $state(place()) // seconds into the song
  let cue = $state<number>() // where a hand is winding it to
  const spot = $derived(cue ?? at)
  const clock = (s: number) => `${Math.floor(s / 60)}:${`${Math.floor(s % 60)}`.padStart(2, '0')}`

  const sleeves: Record<string, Element> = {}

  // The screen: the sound in 16 bars. A record that is new on the player shows the first word of its name first.
  const COLUMNS = 48
  const ROWS = 9
  const STEP = 12
  let played = false
  let last = music.track
  let named = 0 // until then
  function lights(canvas: HTMLCanvasElement) {
    const pen = canvas.getContext('2d')!
    const glow = new Float32Array(COLUMNS * ROWS)
    const pitches = new Uint8Array(1024)
    $effect(() => {
      const { on } = music
      played ||= on && !prefersReducedMotion.current
      named = on && now.id !== last ? performance.now() + 1300 : 0
      last = now.id
      const dot = bead(now.color)
      const word = spell(short(now.name.replace('The ', '')).split(' ')[0])
      const name = new Set(word.dots.map(({ column, row }) => (row + 1) * COLUMNS + column + Math.floor((COLUMNS - word.width) / 2)))
      let fresh = true // a new color paints every light again, after that only the ones that change
      let odd = false
      let frame = requestAnimationFrame(function draw() {
        // Lamps need no more than 30 pictures a second, and the app has other work.
        if ((odd = !odd)) return void (frame = requestAnimationFrame(draw))
        at = Math.floor(place() * 4) / 4 // a quarter of a second is half a pixel
        let settled = true
        const bars = played && performance.now() > named
        if (on) hear(pitches)
        else pitches.fill(0)
        for (let x = 0; x < COLUMNS; x++) {
          const bar = Math.floor(x / 3)
          // From 60 Hz to 9 kHz. High ones are quieter in any song, so they count for more.
          const pitch = pitches[Math.round(2.6 * 1.33 ** bar)] / 255
          const tall = Math.max(1, Math.round((pitch * (0.8 + bar * 0.035)) ** 1.7 * ROWS * 1.15))
          for (let y = 0; y < ROWS; y++) {
            const cell = y * COLUMNS + x
            const goal = +(bars ? x % 3 < 2 && ROWS - y <= tall : name.has(cell))
            if (glow[cell] === goal && !fresh) continue
            glow[cell] += (goal - glow[cell]) * (goal ? 0.7 : 0.3)
            if (Math.abs(goal - glow[cell]) > 0.02) settled = false
            else glow[cell] = goal
            pen.clearRect(x * STEP, y * STEP, STEP, STEP)
            if (glow[cell] < 0.03) continue
            pen.globalAlpha = glow[cell]
            pen.drawImage(dot, x * STEP + 1, y * STEP + 1, STEP - 2, STEP - 2)
          }
        }
        fresh = false
        if (on || !settled) frame = requestAnimationFrame(draw)
      })
      return () => cancelAnimationFrame(frame)
    })
  }

  /** The picture on a sleeve, in beads. */
  const print = (art: string) => (canvas: HTMLCanvasElement) => {
    const pen = canvas.getContext('2d')!
    const step = canvas.width / 11
    art.split(' ').forEach((row, y) =>
      [...row].forEach((dot, x) => {
        pen.globalAlpha = dot === '#' ? 1 : 0.14
        pen.drawImage(bead('#fff'), (x + 1.08) * step, (y + 1.08) * step, step * 0.84, step * 0.84)
      }),
    )
  }
</script>

{#snippet order(on: boolean, label: string, path: string, next: typeof music.order)}
  <button class="order" aria-label={label} title={label} aria-pressed={on} onclick={() => setOrder(next)}><svg viewBox="0 0 16 16" width="16" height="16" aria-hidden="true"><path d={path} /></svg></button>
{/snippet}

<dialog
  {@attach (node) => (node.showModal(), node.querySelector<HTMLElement>('.go')!.focus())}
  out:leave|global
  {onclose}
  oncancel={(e) => (e.preventDefault(), onclose())}
  aria-labelledby="music-title"
>
  <div class={['stage', { on: music.on }]} style:--color={now.color}>
    <h2 id="music-title">{t('Music')}</h2>
    <Deck record={now} at={spot / now.seconds} sleeve={(id) => sleeves[id]} bind:cue />
    <div class="panel">
      {#key now.id}
        <p class="name"><strong>{now.name}</strong><span>HoliznaCC0</span></p>
      {/key}
      <div class="screen">
        <canvas class="lights" width={COLUMNS * STEP} height={ROWS * STEP} aria-hidden="true" {@attach lights}></canvas>
        <div class="line" style:--at={spot / now.seconds}>
          <i></i><b></b>
          <input
            type="range"
            min="0"
            max={now.seconds}
            step="1"
            aria-label={t('Place in the song')}
            aria-valuetext={clock(spot)}
            value={spot}
            oninput={(e) => (cue = +e.currentTarget.value)}
            onchange={(e) => (seek(+e.currentTarget.value), (at = place()), (cue = undefined))}
          />
        </div>
        <p class="time"><span>{clock(spot)}</span><span>{clock(now.seconds)}</span></p>
      </div>
      <div class="keys">
        {@render order(music.order === 'shuffle', t('Shuffle'), 'M1.5 4.5h2.3c1 0 1.8.5 2.4 1.3l3.4 4.4c.6.8 1.4 1.3 2.4 1.3h2.3M1.5 11.5h2.3c1 0 1.8-.5 2.4-1.3M9.6 5.8c.6-.8 1.4-1.3 2.4-1.3h2.3M12.3 2.5l2 2-2 2M12.3 9.5l2 2-2 2', music.order === 'shuffle' ? 'on' : 'shuffle')}
        <button class="button round" aria-label={t('Previous record')} title={t('Previous record')} onclick={() => skip(-1)}><svg viewBox="0 0 16 16" width="16" height="16" aria-hidden="true"><path d="M13 3v10L5.5 8zM3 3h1.8v10H3z" /></svg></button>
        <button class="button main round go" aria-label={music.on ? t('Stop the music') : t('Play music')} title={music.on ? t('Stop the music') : t('Play music')} onclick={() => spin()}>
          <svg class={{ on: music.on }} viewBox="0 0 20 20" width="20" height="20" aria-hidden="true"><path d="M6 3.5v13L16.5 10z" /><path d="M5 4h3.6v12H5zM11.4 4H15v12h-3.6z" /></svg>
        </button>
        <button class="button round" aria-label={t('Next record')} title={t('Next record')} onclick={() => skip(1)}><svg viewBox="0 0 16 16" width="16" height="16" aria-hidden="true"><path d="M3 3v10l7.5-5zM11.2 3H13v10h-1.8z" /></svg></button>
        {@render order(music.order !== 'shuffle', music.order === 'one' ? t('Repeat this record') : t('Repeat all records'), `M2 7.5v-1A2.5 2.5 0 0 1 4.5 4H13M11 2l2 2-2 2M14 8.5v1a2.5 2.5 0 0 1-2.5 2.5H3M5 10l-2 2 2 2${music.order === 'one' ? 'M7.2 7.2l1-.7v3' : ''}`, music.order === 'on' ? 'one' : 'on')}
      </div>
    </div>
  </div>

  <div class="crate">
    {#each records as record, n (record.id)}
      <button class={['record', { chosen: record.id === now.id }]} style:--n={n} aria-pressed={music.on && record.id === now.id} onclick={() => spin(record.id)}>
        <span class="sleeve" bind:this={sleeves[record.id]}>
          {#if record.id !== now.id}<span class="inside"><Vinyl size={92} {record} on={false} /></span>{/if}
          <canvas width="208" height="208" style:background={record.cover} {@attach print(record.art)}></canvas>
        </span>
        <strong><i class="lamp" style:--color={record.color}></i>{record.name}</strong>
        <span class="long">{clock(record.seconds)}</span>
      </button>
    {/each}
  </div>

  <footer>
    <div class="follow">
      <button class="toggle" role="switch" aria-checked={style.follow} aria-labelledby="follow-title" onclick={() => (play.flip(!style.follow), setFollow(!style.follow))}></button>
      <span id="follow-title" title={t('While a record plays, the app takes on its color.')}>{t('Change app color with each song')}</span>
    </div>
    <button class="button main" onclick={onclose}>{t('Done')}</button>
  </footer>
</dialog>

<style>
  dialog {
    width: min(680px, calc(100vw - 24px));
    max-height: calc(100vh - 32px);
    padding: 0;
    overflow: hidden auto;
  }

  .stage {
    position: relative;
    z-index: 1; /* a record flies over the sleeves */
    display: grid;
    grid-template-columns: 300px minmax(0, 1fr);
    gap: 16px 28px;
    padding: 22px 24px 26px;
    background: var(--desk);
    box-shadow: inset 0 3px 8px var(--dusk), inset 0 -1px 0 var(--rim), 0 1px 0 var(--hi);
  }

  /* The light of the record, brighter while it plays. */
  .stage::before {
    content: '';
    position: absolute;
    inset: 0;
    background: radial-gradient(56% 90% at 24% 62%, color-mix(in srgb, var(--color) 46%, transparent), transparent);
    opacity: 0.45;
    transition: opacity 600ms ease;
  }

  .stage.on::before {
    opacity: 1;
  }

  .stage > :global(*) {
    position: relative;
  }

  h2 {
    grid-column: 1 / -1;
  }

  .panel {
    display: flex;
    flex-direction: column;
    justify-content: space-between;
    min-width: 0;
  }

  .name {
    display: grid;
    animation: turn 300ms var(--ease-out);
  }

  .name strong {
    font-size: 20px;
    font-weight: 600;
    line-height: 1.3;
  }

  .name span,
  .long {
    color: var(--quiet);
    font-size: 13px;
  }

  .panel .screen {
    padding: 12px 14px 8px;
  }

  .lights {
    display: block;
    width: 100%;
    max-width: 288px;
    margin: auto;
    border-radius: 0;
    background: radial-gradient(circle, var(--unlit) 32%, transparent 38%) 0 0 / calc(100% / 48) calc(100% / 9);
    box-shadow: none;
  }

  /* A row of dots that light up as far as the song is. */
  .line {
    --dots: 0 50% / 8px 8px repeat-x;
    position: relative;
    height: 22px;
    margin-top: 6px;
    border-radius: 6px;
    background: radial-gradient(circle, rgb(255 255 255 / 0.2) 1.2px, transparent 1.7px) var(--dots);
  }

  .line i {
    position: absolute;
    inset: 0;
    background: radial-gradient(circle, color-mix(in oklab, var(--color) 80%, #fff) 1.7px, transparent 2.2px) var(--dots);
    clip-path: inset(0 calc(100% - var(--at) * 100%) 0 0);
  }

  .line b {
    position: absolute;
    top: 5px;
    left: calc(var(--at) * (100% - 12px));
    width: 12px;
    height: 12px;
    border-radius: 50%;
    background: var(--bead), var(--color);
    box-shadow: var(--led), 0 0 8px var(--color);
    transition: transform 140ms var(--ease-out);
  }

  .line:hover b {
    transform: scale(1.25);
  }

  .line input::-webkit-slider-thumb {
    appearance: none;
    width: 12px;
    height: 22px;
  }

  .time {
    display: flex;
    justify-content: space-between;
    color: var(--quiet);
    font-size: 12px;
    font-variant-numeric: tabular-nums;
  }

  .keys {
    display: flex;
    gap: 12px;
    align-items: center;
    justify-content: center;
  }

  .round {
    display: grid;
    place-items: center;
    width: 38px;
    height: 38px;
    padding: 0;
    border-radius: 50%;
  }

  /* Pressed in and lit while it is on. */
  .order {
    display: grid;
    place-items: center;
    width: 36px;
    height: 36px;
    padding: 0;
    border: 0;
    border-radius: 50%;
    background: none;
    color: var(--quiet);
    transition: background-color 140ms ease, box-shadow 140ms ease, color 140ms ease;
  }

  .order:hover {
    color: var(--ink);
  }

  .order[aria-pressed='true'] {
    background: var(--well);
    box-shadow: var(--pressed);
    color: color-mix(in oklab, var(--color) 72%, var(--ink));
  }

  .order svg {
    fill: none;
    stroke: currentColor;
    stroke-linecap: round;
    stroke-linejoin: round;
    stroke-width: 1.5;
  }

  .go {
    width: 52px;
    height: 52px;
  }

  .button svg {
    fill: currentColor;
  }

  .go path {
    transform-origin: center;
    transition: transform 200ms var(--ease-out), opacity 140ms ease;
  }

  .go svg:not(.on) path + path,
  .go .on path:first-child {
    opacity: 0;
    transform: scale(0.7);
  }

  .crate {
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    gap: 8px;
    padding: 14px 14px 4px;
  }

  .record {
    display: grid;
    justify-items: start;
    padding: 10px;
    border: 0;
    border-radius: 16px;
    background: none;
    text-align: left;
    transition: background-color 140ms ease;
    animation: turn 320ms var(--ease-out) calc(var(--n) * 28ms) backwards;
  }

  .record:hover {
    background: var(--hover);
  }

  .record:active .sleeve {
    transform: scale(0.975);
  }

  .record strong {
    display: flex;
    align-items: center;
    margin-top: 10px;
    font-weight: 500;
  }

  /* Lights up in front of the name of the one on the player. */
  .lamp {
    width: 9px;
    height: 9px;
    margin-right: -9px;
    border-radius: 50%;
    background: var(--bead), var(--color);
    box-shadow: var(--led), 0 0 8px color-mix(in srgb, var(--color) 60%, transparent);
    opacity: 0;
    transform: scale(0.5);
    transition: margin 240ms var(--ease-out), transform 240ms var(--ease-out), opacity 140ms ease;
  }

  .chosen .lamp {
    margin-right: 7px;
    opacity: 1;
    transform: none;
  }

  .sleeve {
    position: relative;
    display: block;
    width: 104px;
    height: 104px;
    transition: transform 140ms var(--ease-out);
  }

  .sleeve canvas {
    position: relative;
    display: block;
    width: 104px;
    height: 104px;
    border-radius: 6px;
    box-shadow: inset 0 1px 0 rgb(255 255 255 / 0.4), inset -5px 0 6px -4px rgb(0 0 0 / 0.35), 0 1px 2px var(--dusk), 0 8px 16px -6px var(--dusk);
  }

  .inside {
    position: absolute;
    top: 6px;
    left: 8px;
    transform: translateX(14px);
    transition: transform 320ms var(--ease-out);
  }

  .record:hover .inside {
    transform: translateX(38px);
  }

  footer {
    position: sticky;
    bottom: 0;
    z-index: 2;
    display: flex;
    gap: 16px;
    align-items: center;
    justify-content: space-between;
    padding: 14px 24px 20px;
    background: var(--card);
  }

  input {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    margin: 0;
    appearance: none;
    background: none;
    opacity: 0;
    cursor: pointer;
  }

  .follow {
    display: flex;
    gap: 12px;
    align-items: center;
  }

  @keyframes turn {
    from {
      opacity: 0;
      transform: translateY(8px);
    }
  }

  @media (max-width: 660px) {
    .stage {
      grid-template-columns: minmax(0, 1fr);
      justify-items: center;
      padding-inline: 16px;
    }

    h2 {
      justify-self: start;
    }

    .panel {
      gap: 14px;
      width: min(100%, 340px);
    }
  }

  @media (max-width: 440px) {
    .crate {
      grid-template-columns: repeat(2, minmax(0, 1fr));
    }
  }

  @media (prefers-reduced-motion: reduce) {
    .name,
    .record {
      animation: none;
    }

    .inside {
      transition: none;
    }
  }
</style>
