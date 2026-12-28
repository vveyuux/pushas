<script lang="ts">
  /** Foil, for what is new and has no account yet. No account has a color like it. `turn` tells two sheets apart, and `foil.ts` moves the light, which finds `logo` in the lines. `pale` is for a repo that goes nowhere yet. */
  let { turn = 0, logo, pale = false }: { turn?: number; logo?: string; pale?: boolean } = $props()
</script>

<!-- Every layer is drawn once. Only where it is changes, and that costs next to nothing. -->
<span class={['foil', { pale }]} style:--turn={turn} aria-hidden="true">
  <i class="colors"></i>
  <i class="bands"></i>
  <i class="light glint"></i>
  <i class="light engraved">
    <i class={['stays', { faint: logo }]}><i class="paint"></i></i>
    {#if logo}<i class="stays full"><i class="logo" style:clip-path="path('{logo}')"><i class="paint"></i></i></i>{/if}
  </i>
</span>

<style>
  .foil {
    --x: calc(var(--foil-x, 0.5) - 0.5);
    --y: calc(var(--foil-y, 0.5) - 0.5);
    position: absolute;
    inset: 0;
    overflow: hidden;
    border-radius: inherit;
    background: #d9d6ff;
  }

  i {
    position: absolute;
    inset: 0;
    pointer-events: none;
  }

  :global([data-shines]) i {
    will-change: transform;
  }

  .colors {
    inset: -60%;
    background: linear-gradient(calc(122deg + var(--turn) * 17deg), #ffc2e4, #ffe3b0, #d8ffc9, #aef4ff, #c3ccff, #f0c0ff, #ffc2e4, #ffe3b0, #d8ffc9, #aef4ff);
    transform: translate(calc(var(--x) * -44%), calc(var(--y) * -44%));
  }

  .pale {
    background: #dddce6;
  }

  .pale .colors {
    opacity: 0.3;
  }

  .bands {
    inset: -30% -90%;
    background: repeating-linear-gradient(calc(102deg + var(--turn) * 9deg), rgb(255 255 255 / 0) 0 5%, rgb(255 255 255 / 0.62) 11%, rgb(120 120 170 / 0.16) 15%, rgb(255 255 255 / 0) 21%);
    transform: translate(calc(var(--x) * 44%), calc(var(--y) * 22%));
  }

  .light {
    opacity: 0;
    transform: translate(calc(var(--x) * 100%), calc(var(--y) * 100%));
    transition: opacity 260ms ease;
  }

  :global([data-lit]) .light {
    opacity: 1;
  }

  :global([data-lit]) .pale .engraved {
    opacity: 0.55;
  }

  .glint {
    inset: -40%;
    background: radial-gradient(closest-side, rgb(255 255 255 / 0.75), rgb(255 255 255 / 0));
    transform: translate(calc(var(--x) * 55.5%), calc(var(--y) * 55.5%));
  }

  /* A round window that goes with the light, over fine lines that stay where they are. */
  .engraved {
    inset: -30%;
    -webkit-mask-image: radial-gradient(closest-side, #000 35%, transparent);
    mask-image: radial-gradient(closest-side, #000 35%, transparent);
    transform: translate(calc(var(--x) * 62.5%), calc(var(--y) * 62.5%));
  }

  .stays {
    -webkit-mask-image: repeating-linear-gradient(121deg, var(--between, transparent), #000 0.6px, #000 1.1px, var(--between, transparent) 1.7px, var(--between, transparent) 3.2px);
    mask-image: repeating-linear-gradient(121deg, var(--between, transparent), #000 0.6px, #000 1.1px, var(--between, transparent) 1.7px, var(--between, transparent) 3.2px);
    transform: translate(calc(var(--x) * -62.5%), calc(var(--y) * -62.5%));
    inset: -30%;
  }

  .faint {
    opacity: 0.28;
  }

  .full {
    --between: rgb(0 0 0 / 0.38);
  }

  /* Cut out, as an image in the mask is drawn again for every step of the light. */
  .logo {
    inset: calc(50% - 12px) auto auto calc(50% + 22px);
    width: 24px;
    height: 24px;
    transform: scale(5.33);
  }

  /* Their colors go by under them. */
  .paint {
    inset: -60%;
    background: repeating-linear-gradient(60deg, #ff4fb0, #ff9a1f 6%, #2fcf80 12%, #1fb0ff 18%, #8a63ff 24%, #ff4fb0 30%);
    transform: translate(calc(var(--x) * 30%), calc(var(--y) * 30%));
  }

  /* As big as the other one, once the logo is. */
  .logo .paint {
    inset: -60px -96px;
  }
</style>
