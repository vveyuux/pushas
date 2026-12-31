<script lang="ts">
  /** A tag of a repo: a button with a bulb behind glass in its color. */
  let {
    name,
    color = '#74747e',
    count,
    lit = false,
    small = false,
    hollow = false,
    title = name,
    onclick,
    oncontextmenu,
    onpointerdown,
  }: {
    name: string
    /** Without one the glass is clear. */
    color?: string
    /** How many repos have it. */
    count?: number
    /** The bulb burns: the one you look at, or one that is on this repo. */
    lit?: boolean
    /** On a repo in the list. */
    small?: boolean
    /** Its place while it is in your hand, or where it would go. As big as it is, so nothing moves when it lies there. */
    hollow?: boolean
    title?: string
    onclick?: () => void
    oncontextmenu?: (event: MouseEvent) => void
    onpointerdown?: (event: PointerEvent) => void
  } = $props()
</script>

<button type="button" class={['sticker', { lit, small, hollow, high: !/[\p{Ll}\p{Lo}]/u.test(name) }]} style:--color={color} aria-pressed={small ? undefined : lit} {title} onclick={() => onclick?.()} {oncontextmenu} {onpointerdown}>
  <span>{name}</span>{#if count !== undefined}<small>{count}</small>{/if}
</button>

<style>
  /* The frame. It is dark by day too, as around every screen here. */
  .sticker {
    position: relative;
    isolation: isolate;
    display: inline-flex;
    flex: 0 1 auto;
    gap: 8px;
    align-items: center;
    min-width: 0;
    max-width: 202px;
    height: 34px;
    margin: -1px; /* the line around it takes no room */
    padding: 0 14px;
    border: 1px solid rgb(0 0 0 / 0.55);
    border-radius: 11px;
    background: linear-gradient(rgb(255 255 255 / 0.28) 1px, transparent 1px) padding-box, linear-gradient(#55555d, #222226) padding-box;
    /* There are dozens of these and a shadow takes long to draw, also without a blur. So only the edge below is one. */
    box-shadow: 0 3px 0 -1px var(--dusk);
    color: color-mix(in oklab, var(--color) 38%, #fff);
    font-size: 13.5px;
    font-weight: 600;
    line-height: 1;
    white-space: nowrap;
    transition: color 160ms ease, transform 160ms var(--ease-out);
  }

  /* The copy in your hand lies right on it, line and all. */
  :global(.carried) > .sticker {
    margin: 0;
  }

  /* The glass, and over it the same glass with the light on. */
  .sticker::before,
  .sticker::after {
    content: '';
    position: absolute;
    inset: 3px;
    z-index: -1;
    border-radius: 7px;
  }

  .sticker::before {
    outline: 1px solid rgb(0 0 0 / 0.7); /* not a border: each of these would be cut to its curve one by one */
    background:
      repeating-linear-gradient(90deg, rgb(255 255 255 / 0.055) 0 1px, transparent 1px 3px),
      linear-gradient(rgb(0 0 0 / 0.42), transparent 4px),
      linear-gradient(rgb(255 255 255 / 0.2), transparent 42%),
      radial-gradient(70% 90% at 50% 100%, color-mix(in oklab, var(--color) 70%, #000), transparent),
      color-mix(in oklab, var(--color) 38%, #0b0b0d);
  }

  /* A bulb is on at once and goes out slowly. */
  .sticker::after {
    background:
      repeating-linear-gradient(90deg, rgb(255 255 255 / 0.12) 0 1px, transparent 1px 3px),
      radial-gradient(65% 85% at 50% 55%, rgb(255 255 255 / 0.62), rgb(255 255 255 / 0.24)),
      var(--color);
    box-shadow: inset 0 0 0 1px rgb(255 255 255 / 0.45), 0 0 8px var(--color), 0 0 16px color-mix(in oklab, var(--color) 70%, transparent);
    visibility: hidden; /* or it is drawn all the same */
    opacity: 0;
    transition: opacity 300ms ease, visibility 0s 300ms;
  }

  .lit::after {
    visibility: visible;
    opacity: 1;
    transition: opacity 90ms ease;
  }

  .sticker:hover:not(.lit) {
    color: color-mix(in oklab, var(--color) 14%, #fff);
  }

  /* Stays in while it burns. */
  .lit {
    color: #121214;
    transform: translateY(1px);
    transition-duration: 90ms;
  }

  .sticker:active {
    transform: translateY(1.5px) scale(0.975);
  }

  span {
    overflow: hidden;
    padding-block: 5.5px 6.5px; /* room for the marks above and below Thai letters. It stands on one line with the number */
    text-overflow: ellipsis;
  }

  small {
    font-size: 12px;
    font-variant-numeric: tabular-nums;
    font-weight: 500;
    opacity: 0.85;
  }

  /* A socket with a glow in it, that waits for the bulb. */
  .hollow {
    border-color: transparent;
    background: color-mix(in srgb, var(--color) 20%, rgb(0 0 0 / 0.3)) padding-box;
    box-shadow: inset 0 0 0 1.5px color-mix(in srgb, var(--color) 75%, transparent), 0 0 9px color-mix(in srgb, var(--color) 50%, transparent);
  }

  .hollow > * {
    visibility: hidden;
  }

  .hollow::before,
  .hollow::after {
    display: none;
  }

  .small {
    max-width: 138px;
    height: 24px;
    padding: 0 9px;
    border-color: rgb(0 0 0 / 0.5);
    border-radius: 8px;
    box-shadow: 0 2px 0 -1px color-mix(in srgb, var(--dusk) 60%, transparent);
    font-size: 11.5px;
  }

  .small::before,
  .small::after {
    inset: 2px;
    border-radius: 5px;
  }

  .small::after {
    box-shadow: inset 0 0 0 1px rgb(255 255 255 / 0.4), 0 0 8px color-mix(in oklab, var(--color) 80%, transparent);
  }

  .small span {
    padding-block: 3px 5px;
  }

  /* Only capitals and digits: nothing goes below the line, so that is a bit lower to have them in the middle of the glass. */
  .high span {
    padding-block: 6.5px 5.5px;
  }

  .small.high span {
    padding-block: 3.5px 4.5px;
  }

  /* The whole list changes at once with these, see turn(). */
  .small,
  .small::after {
    transition: none;
  }

  @media (prefers-reduced-motion: reduce) {
    .sticker,
    .sticker::after {
      transition: none;
    }

    .sticker:active {
      transform: none;
    }
  }
</style>
