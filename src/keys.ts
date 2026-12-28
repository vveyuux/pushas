import { mac } from './theme.svelte'

/** The Latin letter on a key, also when the keyboard writes Thai. Empty for all other keys. */
export const letter = ({ key, code }: KeyboardEvent) => (/^[a-z]$/i.test(key) ? key : code.startsWith('Key') ? code[3] : '').toLowerCase()

/** What to hold down for a command, as it stands on the keyboard. */
export const cmd = mac ? '⌘' : 'Ctrl'
