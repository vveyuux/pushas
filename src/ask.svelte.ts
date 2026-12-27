type Options = { title: string; okLabel: string; /** `warning` when something could be lost. */ kind?: 'warning' }
export type Asked = Options & { text: string; answer: (yes: boolean) => void }

/** What the app wants to know before it goes on. App.svelte shows it over everything else. */
export const question = $state<{ now?: Asked }>({})

export function ask(text: string, options: Options) {
  question.now?.answer(false)
  return new Promise<boolean>((resolve) => {
    let done = false
    const asked: Asked = {
      ...options,
      text,
      answer(yes) {
        if (done) return
        done = true
        question.now = undefined
        resolve(yes)
      },
    }
    question.now = asked
  })
}
