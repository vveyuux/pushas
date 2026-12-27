<script lang="ts">
  import { strokes, type Stroke } from './strokes'

  /** One of the icons on the keys. */
  let { name, size = 20 }: { name: Stroke; size?: number } = $props()
</script>

<svg class="stroke" viewBox="0 0 20 20" width={size} height={size} aria-hidden="true">
  <path d={strokes[name][0]} /><path class="moves" d={strokes[name][1]} />
</svg>

<style>
  svg {
    display: block;
    flex-shrink: 0;
    fill: none;
    stroke: currentColor;
    stroke-linecap: round;
    stroke-linejoin: round;
    stroke-width: 1.5;
  }
</style>
