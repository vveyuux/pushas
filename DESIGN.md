# The look of PushAs

**Hi-Fi Skeuomorphism.** PushAs looks like a piece of hi-fi gear: real keys, glass lamps and dot-matrix displays, with the calm and motion of a modern app.

The name is our own. To look for others like it, search for *modern skeuomorphism*, *tactile UI* or *hardware-inspired UI*.

## What makes it

1. **Everything is a thing.** A key has an edge and goes in when you press it. A tag is a button with a bulb behind glass, an account is a folder, music is a record player, a shade is a knob.
2. **Light is state.** Lit is on or chosen, dark is off. Never say that with a color alone: the lamp burns, or the key stays in.
3. **Dots are the signature.** Titles, numbers, the letter of a repo and the chart of commits are all dots, as on an LED display.
4. **The ground is quiet.** Surfaces are gray. Strong colors belong to accounts, tags and states.
5. **Things have weight.** They glide to a new place, lean when you carry them and land where they stay. They do not vanish and come up somewhere else.

It is not the leather and wood of iOS 6: a thing looks real to say that you can press it, and whether it is on. It is not neumorphism: every key has an edge and clear contrast. It is not glassmorphism: glass is only over a lamp.

## Material

The light comes from above. All of it is in `:root` in [`src/app.css`](src/app.css), for light and dark. Use these before you make a new one.

| Token | For |
| --- | --- |
| `--desk`, `--panel`, `--card` | From the back to the front: the window, the big sheet, a card or a window over it |
| `--well` with `--well-shadow` | What lies deeper: a list, a field |
| `--tile`, `--sheen` and `--key` | A key that stands out |
| `--ink`, `--gloss` and `--inked` | The key for what to do next, one in a place |
| `--pressed` | A key that is down, or stays down |
| `--plate`, `--float` | The shadow of the sheet, and of what is over everything |
| `--screen`, `--unlit` | A display, and its dots that are off. It is dark by day too |
| `--lamp`, `--glow` | A light in the color of the look you chose |

- **Corners:** 999px for pills and round keys, 14 to 22px for sheets and windows, 9 to 12px for keys, 6 to 8px for what is small. What lies in something has a smaller radius than that.
- **Letters:** Anuphan, for English and Thai, 14px. A display uses `Letter.svelte`. Its dots only know the signs in `glyphs.ts`, and other scripts use the font.

## Color

- Colors of accounts and tags are a hue and a tone from 1 to 11 in OKLCH, so all of them are equally bright. See [`src/color.ts`](src/color.ts).
- **Orange says "look at this"** beside a repo or an account (`--alert`). That is why an account can not be orange. A tag can.
- `--tint` is the color of the look. It goes into the surfaces a little, and into the lamps a lot.
- Look at everything in light and in dark. One of the two always shows what the other hides.

## Motion

| What | How |
| --- | --- |
| Press a key | 140ms, `--ease-out`. It is down at once |
| A lamp | On in 90ms, off in 300ms, as a real one |
| Make room, or give it back | `smooth` in `leave.ts`, 220ms |
| Rows that change places | `flow.ts`, 300ms |
| A window | In 220ms, out 200ms, the way it came |

- **A chosen thing comes up in place.** A ring or a light grows where it is. It does not slide over from the last one.
- **Nothing moves or comes up because you point at it.** Pointing may change a color or a shadow. What you can do with a thing is a press, a drag, a right click or a window.
- **Drag to put in order,** wherever there is an order. The others make room, Escape puts it back, and Alt with an arrow does the same.
- **No jump, no flash, no scroll bar for a moment.** Each of these is a bug, also for one frame.
- With reduced motion, things change without a way in between.

## Sound

A press, a switch and a drag each have a sound of their own, in three kits. It belongs to what you did. Nothing makes a sound by itself, except when something is done or went wrong. See [`src/sound.svelte.ts`](src/sound.svelte.ts).

## What it must not cost

Real looks are slow to draw. What we measured:

- **A shadow is slow, also without a blur.** Where there are dozens of one thing, use a border, an outline or a gradient, and one shadow at most. `Sticker.svelte` does.
- **Move with `transform` and `opacity` only.** A mask or a size that changes in every frame stutters.
- **A layer of its own (`will-change`) helps only what changes beside many others,** as the tags over the list. Elsewhere it made windows open later. Measure before and after.
- **`hold` in `leave.ts`** lets an animation wait until everything in it is drawn.

## Before something new is done

- [ ] In light and dark, English and Thai, at 1120, 760 and 400 pixels wide
- [ ] With the keyboard, and with reduced motion
- [ ] Letters are in the middle of their button: small ones, capitals, digits and Thai
- [ ] The frames in between, not only the first and the last
- [ ] In the real app, with what an earlier version kept
- [ ] How it works (`help.ts`), the README and the version log (`changes.ts`)
