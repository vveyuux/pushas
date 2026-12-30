<script lang="ts" module>
  import type { Text } from './i18n.svelte'
  import { mac } from './theme.svelte'

  const [C, S, A, D] = mac ? ['⌘', '⇧', '⌥', '⌫'] : ['Ctrl', 'Shift', 'Alt', 'Del']
  /** A part between two keys that is no key itself. */
  const click = '*'
  type Line = [keys: string[], does: Text]
  const groups: { name: Text; lines: Line[] }[] = [
    {
      name: 'Everywhere',
      lines: [
        [[C, 'K'], 'Find a command, a repo or a branch'],
        [[C, 'F'], 'Look for a repo, or in the history of one'],
        [[C, '/'], 'Keyboard shortcuts'],
        [['Esc'], 'Close what is on top'],
        [[click], 'Right click: all you can do with it'],
      ],
    },
    {
      name: 'Open repos',
      lines: [
        [['Ctrl', 'Tab'], 'The next repo'],
        [[C, '1'], 'The first one, and so on up to 9'],
        [[C, 'W'], 'Close its tab'],
        [[A, '←', '→'], 'Move its tab'],
        [[click, click], 'Double click a branch: switch to it'],
      ],
    },
    {
      name: 'Changes',
      lines: [
        [['↑', '↓'], 'Another file'],
        [[S, '↑', '↓'], 'Choose more'],
        [[C, click], 'Choose one more, or one less'],
        [[S, click], 'Choose all up to here'],
        [[C, 'A'], 'Choose all'],
        [['Space'], 'Stage or unstage'],
        [[D], 'Discard'],
        [[C, '↵'], 'Commit, while you write the message'],
      ],
    },
    {
      name: 'Lines of a file',
      lines: [
        [['↑', '↓'], 'Another line'],
        [['Space'], 'Choose the line'],
        [[S, '↑', '↓'], 'Choose more'],
        [['↵'], 'Stage or unstage what you chose'],
      ],
    },
    {
      name: 'History',
      lines: [
        [['↑', '↓'], 'Another commit'],
        [[S, '↑', '↓'], 'Choose more'],
        [[C, click], 'Choose one more, or one less'],
        [['↵'], 'The next one that was found'],
        [[S, '↵'], 'The one before that'],
      ],
    },
    {
      name: 'Tidy up commits',
      lines: [
        [[A, '↑', '↓'], 'Move the commit'],
        [['↵'], 'Change the message'],
        [['S'], 'Put it in the one before'],
        [[D], 'Leave it out'],
      ],
    },
    {
      name: 'Who wrote each line',
      lines: [
        [['↑', '↓'], 'Lines of another commit'],
        [['↵'], 'Show this commit'],
        [['←'], 'See the file before this change'],
        [[A, '→'], 'Back to the newer version'],
      ],
    },
  ]
</script>

<script lang="ts">
  import { t } from './i18n.svelte'
  import { letter } from './keys'
  import { leave, show } from './leave'

  /** All keys there are. Those you press go down here too. */
  let { onclose }: { onclose: () => void } = $props()

  const names: Record<string, string> = { Meta: '⌘', Control: 'Ctrl', Shift: S, Alt: A, Backspace: D, Delete: D, Enter: '↵', ' ': 'Space', ArrowUp: '↑', ArrowDown: '↓', ArrowLeft: '←', ArrowRight: '→', '/': '/' }
  let down = $state.raw(new Set<string>())
  const name = (event: KeyboardEvent) => names[event.key] ?? letter(event).toUpperCase()

  function press(event: KeyboardEvent) {
    down = new Set(down).add(name(event))
  }
  function release(event: KeyboardEvent) {
    // A Mac tells of no other key that comes up while ⌘ is held.
    const next = event.key === 'Meta' ? new Set<string>() : new Set(down)
    next.delete(name(event))
    down = next
  }
</script>

<svelte:window onkeydown={press} onkeyup={release} onblur={() => (down = new Set())} />

<dialog {@attach show} out:leave|global {onclose} oncancel={(e) => (e.preventDefault(), onclose())} aria-labelledby="keys-title">
  <h2 id="keys-title">{t('Keyboard shortcuts')}</h2>
  <div class="scroll"><div class="groups">
    {#each groups as group (group.name)}
      <section>
        <h3>{t(group.name)}</h3>
        <dl>
          {#each group.lines as [keys, does] (does)}
            <div>
              <dt>{t(does)}</dt>
              <dd>{#each keys as key, i (i)}{#if key === click}<svg viewBox="0 0 20 20" width="19" height="19" aria-label={t('click')}><path d="M10 2.5a5 5 0 0 1 5 5v5a5 5 0 0 1-10 0v-5a5 5 0 0 1 5-5zM5 8.5h10" /><path class={['side', { right: keys.length === 1 }]} d="M10 3v5.5H5.5V7.5A4.5 4.5 0 0 1 10 3z" /></svg>{:else}<kbd class={['cap', { down: down.has(key) }]}>{key}</kbd>{/if}{/each}</dd>
            </div>
          {/each}
        </dl>
      </section>
    {/each}
  </div></div>
  <footer><button class="button main" onclick={onclose}>{t('Done')}</button></footer>
</dialog>

<style>
  dialog {
    width: min(800px, calc(100vw - 24px));
    max-height: calc(100vh - 32px);
  }

  dialog[open] {
    display: flex;
    flex-direction: column;
    gap: 16px;
  }

  .scroll {
    flex: 0 1 auto;
    min-height: 0;
    margin: 0 -12px;
    padding: 2px 12px 0;
    overflow: hidden auto;
  }

  /* Inside of what scrolls, or more columns come up beside it. */
  .groups {
    columns: 2 300px;
    column-gap: 14px;
  }

  /* As a block its margin would go on at the top of the next column. */
  section {
    display: inline-block;
    width: 100%;
    margin-bottom: 14px;
    padding: 12px 14px 8px;
    border-radius: 15px;
    background: var(--well);
    box-shadow: var(--well-shadow);
    break-inside: avoid;
  }

  h3 {
    margin: 0 0 5px;
    font-size: 13px;
    font-weight: 600;
  }

  dl,
  dd {
    margin: 0;
  }

  dl > div {
    display: flex;
    gap: 14px;
    align-items: center;
    justify-content: space-between;
    min-height: 32px;
  }

  dt {
    min-width: 0;
    line-height: 19px;
  }

  dd {
    display: flex;
    flex-shrink: 0;
    gap: 4px;
    align-items: center;
  }

  kbd {
    font-family: inherit;
    transition: box-shadow 90ms ease, color 90ms ease, transform 90ms ease;
  }

  .down {
    box-shadow: var(--pressed);
    color: var(--lamp);
    transform: translateY(1px);
  }

  svg {
    fill: none;
    stroke: var(--quiet);
    stroke-width: 1.4;
  }

  .side {
    fill: var(--lamp);
    stroke: none;
  }

  .right {
    transform: scaleX(-1);
    transform-origin: 10px 0;
  }

  footer {
    display: flex;
    justify-content: flex-end;
  }
</style>
