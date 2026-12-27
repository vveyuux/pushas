<script lang="ts">
  import { prefersReducedMotion } from 'svelte/motion'
  import { scenes } from './scenes'

  /** Plays one of the scenes, rests at the end, and plays it again. */
  let { id }: { id: string } = $props()

  const REST = 4000

  let canvas: HTMLCanvasElement
  let width = $state(0)
  let height = $state(0)
  let faded = $state(false)

  $effect(() => {
    if (!width || !height) return
    const { lasts, draw } = scenes[id]
    const scale = window.devicePixelRatio
    canvas.width = Math.round(width * scale)
    canvas.height = Math.round(height * scale)
    const pen = canvas.getContext('2d')!
    pen.scale(scale, scale)
    let frame = 0
    let timer: ReturnType<typeof setTimeout>
    let time = prefersReducedMotion.current ? lasts : 0
    let last = 0
    const play = (now: number) => {
      time += Math.min(50, last ? now - last : 0) / 1000 // it waits while the window is out of sight
      last = now
      pen.clearRect(0, 0, width, height)
      draw(pen, time, width, height)
      if (time < lasts) frame = requestAnimationFrame(play)
      else if (!prefersReducedMotion.current) timer = setTimeout(fade, REST) // nothing is drawn meanwhile
    }
    const fade = () => {
      faded = true
      timer = setTimeout(() => {
        time = last = 0
        faded = false
        frame = requestAnimationFrame(play)
      }, 260)
    }
    frame = requestAnimationFrame(play)
    return () => (cancelAnimationFrame(frame), clearTimeout(timer))
  })
</script>

<div class="film" bind:clientWidth={width} bind:clientHeight={height} aria-hidden="true">
  <canvas bind:this={canvas} class={{ faded }}></canvas>
</div>

<style>
  .film {
    position: absolute;
    inset: 0;
    animation: show 260ms ease;
  }

  canvas {
    width: 100%;
    height: 100%;
    transition: opacity 240ms ease;
  }

  .faded {
    opacity: 0;
  }

  @keyframes show {
    from {
      opacity: 0;
    }
  }
</style>
