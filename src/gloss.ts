/** A bead or a tile with light on it from above. Without a color it is only the light, to lay over any color. */
function paint(round: boolean, color?: string) {
  const size = 64
  const canvas = Object.assign(document.createElement('canvas'), { width: size, height: size })
  const pen = canvas.getContext('2d')!
  const fill = (paint: string | CanvasGradient) => {
    pen.fillStyle = paint
    pen.beginPath()
    pen.roundRect(0, 0, size, size, round ? size / 2 : size * 0.21)
    pen.fill()
  }
  if (color) fill(color)
  const under = pen.createLinearGradient(0, size * 0.42, 0, size)
  under.addColorStop(0, 'rgb(0 0 0 / 0)')
  under.addColorStop(1, 'rgb(0 0 0 / 0.3)')
  fill(under)
  const over = round ? pen.createRadialGradient(size * 0.4, size * 0.24, 0, size * 0.4, size * 0.24, size * 0.44) : pen.createLinearGradient(0, 0, 0, size * 0.55)
  over.addColorStop(0, `rgb(255 255 255 / ${round ? 0.62 : 0.36})`)
  over.addColorStop(1, 'rgb(255 255 255 / 0)')
  fill(over)
  return canvas
}

// Painted once per color: one picture per dot is lighter than a shape with a gradient on it.
const painted = new Map<string, HTMLCanvasElement>()
function kept(round: boolean, color?: string) {
  const key = `${round} ${color}`
  let canvas = painted.get(key)
  if (!canvas) painted.set(key, (canvas = paint(round, color)))
  return canvas
}

export const bead = (color?: string) => kept(true, color)
export const tile = (color?: string) => kept(false, color)
