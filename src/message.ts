export type Person = { name: string; email: string }

/** A commit message. Who wrote it with you stands in its last lines, where hosts look for it. */
export function message(subject: string, body: string, people: Person[]) {
  const text = body.trim()
  const end = people.filter((p) => !text.toLowerCase().includes(`<${p.email.toLowerCase()}>`)).map((p) => `Co-authored-by: ${p.name} <${p.email}>`)
  // All such lines have to be together, as the one of who signed it off.
  const more = text.split(/\n\s*\n/).at(-1)!.split('\n').every((line) => /^[\w-]+: \S/.test(line))
  return [subject.trim(), [text, end.join('\n')].filter(Boolean).join(more ? '\n' : '\n\n')].filter(Boolean).join('\n\n')
}

/** The other way around: the body without the people, and who they are. */
export function apart(body: string): { body: string; people: Person[] } {
  const people: Person[] = []
  const lines = body.split('\n').filter((line) => {
    const [, name, email] = line.match(/^co-authored-by:\s*(.*?)\s*<([^<>\s]+)>\s*$/i) ?? []
    if (email) people.push({ name: name || email, email })
    return !email
  })
  return { body: lines.join('\n').trim(), people }
}
