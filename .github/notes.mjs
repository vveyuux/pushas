// Prints the newest entry of What's new as release notes, in English and Thai.
import { changes } from '../src/changes.ts'

const names = { en: { new: 'New', better: 'Better', fixed: 'Fixed' }, th: { new: 'มีอะไรใหม่', better: 'ดีขึ้น', fixed: 'แก้แล้ว' } }
const part = (language) =>
  Object.entries(names[language])
    .filter(([kind]) => changes[0][kind])
    .map(([kind, name]) => `## ${name}\n${changes[0][kind].map((line) => `- ${line[language]}`).join('\n')}`)
    .join('\n\n')

console.log(`${part('en')}\n\n---\n\n${part('th')}`)
