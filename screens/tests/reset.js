// A reset asks once: what becomes of the changes, and what the host still has.
const comes = {}
const animate = Element.prototype.animate
Element.prototype.animate = function (...x) {
  const list = this.parentElement?.closest('.list,ol')
  if (list) comes[list.parentElement.closest('[class]').className.split(' ')[0]] = (comes[list.parentElement.closest('[class]').className.split(' ')[0]] ?? 0) + 1
  return animate.apply(this, x)
}
await openRepo('billing-api', 1)
await z(700)
const m = () => D().querySelector('footer .trigger'),
  // The n-th commit that is in the branch, other than the last one.
  pick = async (n) => {
    for (const row of D().querySelectorAll('.list .row')) {
      row.click()
      await z(120)
      m().click()
      await z(300)
      const it = $$('[popover]:not(dialog):popover-open [role=option]').find((e) => e.innerText.trim() === T0.does[3])
      if (it && !n--) {
        it.click()
        return z(700)
      }
      m().click()
      await z(220)
    }
  },
  way = (i) => D().querySelectorAll('.ways input')[i],
  lit = () => [...D().querySelectorAll('.tray')].map((e) => e.querySelectorAll('.lit').length).join(),
  go = () => D().querySelectorAll('footer .button')[1]
await pick(0)
ok('asks how', D().querySelectorAll('.ways input').length === 3 && way(1).checked && lit() === '1,0,2', [D()?.innerText, lit()])
fit('reset')
const tall = D().offsetHeight
way(0).click()
await z(350)
ok('soft goes to staged', lit() === '1,2,0' && go().classList.contains('main'), lit())
way(2).click()
await z(350)
ok('hard leaves nothing and warns', lit() === '1,0,0' && go().classList.contains('danger'), lit())
ok('nothing jumps', D().offsetHeight === tall, [tall, D().offsetHeight])
ok('says that yours go to the trash', D().querySelectorAll('.ways .text')[2].innerText.length > 60, D().innerText)
await press(go(), 900)
ok('resets', acted().act === 'reset' && acted().how === 'hard' && /^[0-9a-f]{7,}$/.test(acted().id) && !D().querySelector('.ways input'), [acted(), D().querySelector('.ways')?.outerHTML.slice(0, 200)])
ok('and can take it back', toasts().length === 1 && !!act(), toasts())
await clear()
W.after = [3, 3]
await pick(1)
ok('says what the host has', /GitHub/.test(D().querySelector('.host')?.innerText), D().innerText)
fit('reset of pushed ones')
const n = W.acts.length
await press(go(), 900)
ok('and asks nothing after that', W.acts.length === n + 1 && acted().act === 'anyway' && acted().deed.how === 'mixed' && $$('dialog[open]').length === 1, [acted(), $$('dialog[open]').length])
await clear()
await close()

// Every page of a repo gets its rows one after the other.
await openRepo('billing-api')
const b = D().querySelector('.bar .branch')
if (!b.disabled) await press(b, 450)
await menu(ref('feature/refunds').querySelector('.trigger'), T0.compare.replace(/ ?\{name\}.*/, ''))
await z(700)
ok('the files to compare come in', comes.left > 2 || comes.compare > 2, comes)
await close()
await openRepo('billing-api')
await menu([...D().querySelectorAll('.keys .trigger')].at(-1), T0.places)
await z(700)
ok('so do the places', comes.places > 3, comes)

// Both halves of a key in two parts belong together.
await close()
await openRepo('billing-api')
const [one, two] = [D().querySelector('.duo > .key'), D().querySelector('.duo .how')].map((e) => getComputedStyle(e))
ok('one key in two parts, straight where they meet', one.borderRadius === '11px 0px 0px 11px' && two.borderRadius === '0px 11px 11px 0px', [one.borderRadius, two.borderRadius])
const f = D().querySelector('.strip .find')
ok('the ring on hover only changes its color', !f || /0px 0px 0px 1px$|0px 0px 0px 1px,/.test(getComputedStyle(f).boxShadow.replace(/inset.*?(?=,|$)/g, '')), f && getComputedStyle(f).boxShadow)
