<script lang="ts">
  import { untrack } from 'svelte'
  import { hostName, hosts, login, server } from './hosts'
  import { t } from './i18n.svelte'
  import Letter from './Letter.svelte'
  import { logos } from './logos'
  import Picker, { type Option } from './Picker.svelte'
  import { play } from './sound.svelte'

  let { value = $bindable(), user = $bindable(), port = $bindable(), seen }: { value: string; user?: string; port?: number | null; seen: string[] } = $props()

  // Hosts from the repo list come along, so a company server needs no typing.
  const extra = untrack(() => [...new Set([value, ...seen])].filter((h) => h && !hosts.some((k) => k.host === h)))
  const options: Option[] = [
    ...hosts.map((h) => ({ value: h.host, label: h.name, note: login(h.host) === 'key ID' ? 'amazonaws.com' : h.host })),
    ...extra.map((host) => ({ value: host, label: hostName(host), ...(hostName(host) !== host && { note: host }) })),
    { value: '', label: t('Other host') },
  ]
  const now = $derived(options.find((o) => o.value === value)!)

  let typing = $state(false)
  let text = $state('')

  function pick(host: string) {
    ;[value, user, port, text] = [host, '', null, host]
    typing = !host || login(host) === 'key ID' // the region is in the name of that host
    play.tap()
  }
  function type(next: string) {
    text = next
    const typed = server(next)
    ;[value, port] = [typed.host, typed.port]
    if (typed.user) user = typed.user
  }
</script>

{#snippet mark(option: Option)}
  {#if logos[option.value]}
    <svg class={{ black: option.value === 'github.com' || option.value === 'git.sr.ht' }} style:--logo={logos[option.value].color} viewBox="0 0 24 24" width="18" height="18" aria-hidden="true">
      <path d={logos[option.value].path} />
    </svg>
  {:else}
    <Letter label={option.label} color="var(--quiet)" size={20} />
  {/if}
{/snippet}

{#if typing}
  <div class="typed">
    <input
      {@attach (node) => node.focus()}
      class="field"
      bind:value={() => text, type}
      onblur={() => (text = value + (port ? `:${port}` : ''))}
      aria-label={t('Git host')}
      placeholder="git.example.com:22"
      required
      autocapitalize="off"
      spellcheck="false"
    />
    <button type="button" class="button" onclick={() => pick(hosts[0].host)}>{t('List')}</button>
  </div>
{:else}
  <Picker {options} {value} label={t('Git host')} class="field choice" onpick={pick} {mark}>
    {#key value}<span class="swap">{@render mark(now)}{now.label}{port ? `:${port}` : ''}</span>{/key}
  </Picker>
{/if}

<style>
  svg {
    fill: light-dark(var(--logo), color-mix(in oklab, var(--logo) 78%, white));
  }

  .black {
    fill: var(--ink);
  }

  .typed {
    display: flex;
    gap: 6px;
  }
</style>
