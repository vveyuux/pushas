<div align="center">

<img src="icon.svg" alt="" width="128">

# PushAs

**Ever pushed to a work repo with your personal email?**

Git uses one name and email everywhere, unless you set up each repo by hand.<br>With two accounts on one computer, you forget once, and notice after the push.

**PushAs gives every repo its own account.** Choose it once, and git commits and pushes as that account from then on.<br>Commits that already went wrong show up in orange, and the ones you haven't pushed can be fixed with one button.

[**Download**](#download) · [Use it](#use-it) · [What it does](#what-it-does) · [Questions](#questions) · [How it works](#how-it-works)

<picture>
  <source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="docs/main-dark.webp">
  <source media="(prefers-reduced-motion: reduce)" srcset="docs/main-light.webp">
  <source media="(prefers-color-scheme: dark)" srcset="docs/fix-dark.webp">
  <img src="docs/fix-light.webp" alt="Two commits in orange, made with the wrong account. A click lists their repo, its git graph opens, Fix is pressed, and no orange is left">
</picture>

<sub>Before it changes a commit, PushAs asks you once. Commits you already pushed stay as they are.</sub>

</div>

**Is it safe to try?** PushAs works through normal git settings, and *No account* takes them out of a repo again. Your commits only change if you press **Fix**, and your SSH keys stay where they are. There is no server, and it saves no passwords or tokens. [What it changes, exactly](#how-it-works)

## Download

### [Get the latest version](https://github.com/vveyuux/pushas/releases/latest)

Open **Assets** on that page and take the file for your computer.

| | Your computer | File that ends in |
|---|---|---|
| **macOS** | Apple silicon and Intel | `_universal.dmg` |
| **Windows** | 64-bit (x64) | `_x64-setup.exe` |
| **Ubuntu, Debian** | 64-bit (x64) | `_amd64.deb` |
| **Fedora** | 64-bit (x64) | `.x86_64.rpm` |
| **Other Linux** | 64-bit (x64) | `_amd64.AppImage` |

It works with GitHub, GitLab, Bitbucket, Codeberg and other git hosts that take SSH keys. You also need `git` 2.30 or newer and `ssh`. The `.deb` and `.rpm` packages install them if they are missing.

### The first time you open it

PushAs has no paid certificate from Apple or Microsoft, so your computer may warn you once.

- **macOS:** press **Done**, not *Move to Trash*. Then open **System Settings → Privacy & Security**, scroll down and press **Open Anyway**.
- **Windows:** press **More info**, then **Run anyway**.
- **AppImage:** make it runnable first with `chmod +x PushAs_*.AppImage`.

After that PushAs tells you when there is a new version, and installs it when you press **Update**.

## Use it

1. **Add account.** Pick an SSH key you have, or let PushAs create one.
2. **Connect it.** Copy the public key, add it on your git host, then press **Check connection**. PushAs shows the username your pushes will use, and asks you once if the email belongs to that same account.
3. **Add folder.** Choose the folder you keep code in, and pick which of the repos in it to add.
4. **Choose an account** on each repo's tag.

That's all. It works in any terminal, editor or AI agent, also while PushAs is closed.

## What it does

### See your commits, and fix the wrong ones

The dots in the main window are your commits, one column per day, in the color of the account that made them. **Orange means the wrong account.** A new commit drops in by itself, about a second after you make it. Click a day to see its repos and commits, switch to **Year**, or go back in time with the arrows under the chart. Click a name under the chart to see only its repos and dots, and the big number counts just those. Each repo in the list has the same dots for its own commits.

Press a repo's dots for its git graph, with one color per branch. Search it by message, person, day, branch, commit ID or file name. If you haven't pushed the wrong commits yet, **Fix** puts the right name and email on them. The messages, dates and files stay the same, and the commits get new IDs.

The first time, PushAs looks through every commit you ever made and tells you how many have the wrong account. It also asks about emails it doesn't know that come with your name.

<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/graph-dark.webp">
  <img src="docs/graph-light.webp" alt="The git graph of a repo, with one commit in orange and a button to fix it">
</picture>

</div>

### One account for a whole folder

Give a folder an account, and every repo in it uses that account, also the ones you clone later. A repo with its own account keeps it. You can also make git refuse commits in repos that have no account yet.

<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/auto-dark.webp">
  <img src="docs/auto-light.webp" alt="The Automatic accounts window with three folders, each with its own account" width="640">
</picture>

</div>

### Make it yours

Your repos as rows, as cards, or grouped by owner. Light or dark, six backgrounds, an app color that changes with each song, nine app icons, three sound styles, a record player with six lo-fi records, English or Thai. The layouts are above the list, and the rest is in **Settings**, the last button in the dock.

<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/look-dark.webp">
  <img src="docs/look-light.webp" alt="The Appearance window with app icons, backgrounds, theme and language" width="640">
</picture>

</div>

### And also

- **The menu bar** of a Mac shows when a commit can still be fixed, and changes the account of a repo right there.
- **Storage** shows how much disk space each project takes, and how much of that is git history, dependencies and builds. It only reads sizes and never deletes anything.
- **Submodules** have their own account. If one isn't in the list yet, PushAs tells you and adds it with one click.
- **How it works**, in Settings, answers the common questions, each with a short animation. Press a command there to copy it. Its examples are made up, so your emails and keys are never on screen there.

## Questions

<details>
<summary><b>Do my accounts leave my computer?</b></summary>
<br>

No. PushAs has no server and saves no passwords or tokens. It remembers where an SSH key is and never copies it. When it opens, and once an hour after that, it asks GitHub which version is the latest. **Check connection** connects to your git host with your key.

</details>

<details>
<summary><b>Does it work with AI agents?</b></summary>
<br>

Yes, with no setup. They run git, and git reads the account from the repo. The exception is a tool that sets its own identity, for example with `git -c user.email=…` or `GIT_SSH_COMMAND`. That wins over PushAs.

</details>

<details>
<summary><b>Why does <code>gh</code> still use my other account?</b></summary>
<br>

`gh` commands, like opening a pull request, use the account signed in to `gh`, not the one on the repo. Change it with `gh auth switch`.

</details>

<details>
<summary><b>Can two accounts share an SSH key?</b></summary>
<br>

Not on the same git host. There a key belongs to one account, so a second account needs its own. PushAs can create it for you.

</details>

<details>
<summary><b>Git says <code>empty ident name</code>. What now?</b></summary>
<br>

The repo has no account, and you told git to refuse such commits. Choose an account for it in PushAs.

</details>

<details>
<summary><b>How do I uninstall it?</b></summary>
<br>

First set your repos to **No account** and turn off automatic accounts, then remove the app. If the settings folder disappears before that, git skips the missing file and uses your global identity without a warning.

</details>

## How it works

PushAs only writes normal git settings, so git does the work itself.

- **An account** is a small gitconfig file in the PushAs settings folder. It sets `user.name`, `user.email` and `core.sshCommand`, and sends `https://` remotes on that host over SSH.
- **A repo with an account** gets one `include.path` line in its `.git/config`. *No account* removes that line and leaves the rest of the file as it was. Worktrees use the account of the repo they belong to.
- **Automatic accounts** are `includeIf` rules in one file in that same folder. Your global `.gitconfig` gets a single `include.path` line for it, which goes away when you turn everything off.
- **New commits** show up because PushAs looks once a second if a branch file in your repos changed, only while its window is open. It reads the history again only for the repo that did.

## Develop

Needs Node 22, pnpm, Rust and the [Tauri system packages](https://tauri.app/start/prerequisites/).

```sh
pnpm install
pnpm tauri dev
```

Before a pull request, run `pnpm check`, `pnpm test` and `cargo test` in `src-tauri`.

## Credits

Git host logos come from [Simple Icons](https://simpleicons.org) (CC0). They stay trademarks of their owners.

The records are lo-fi songs by [HoliznaCC0](https://freemusicarchive.org/music/holiznacc0/) (CC0).

## License

[MIT](LICENSE)
