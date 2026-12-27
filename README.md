<div align="center">

<img src="icon.svg" alt="" width="128">

# PushAs

**Ever pushed to a work repo with your personal email?**

Git uses one name and email everywhere, unless you set up each repo by hand.<br>With two accounts on one computer, you forget once, and notice after the push.

**PushAs is a git app that gives every repo its own account.** Choose it once, and git commits and pushes as that account from then on, here and in any terminal or editor.<br>Commits that already went wrong show up in orange, and the ones you haven't pushed can be fixed with one button.

[**Download**](#download) · [Use it](#use-it) · [What it does](#what-it-does) · [Questions](#questions) · [How it works](#how-it-works)

<picture>
  <source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="docs/main-dark.webp">
  <source media="(prefers-reduced-motion: reduce)" srcset="docs/main-light.webp">
  <source media="(prefers-color-scheme: dark)" srcset="docs/fix-dark.webp">
  <img src="docs/fix-light.webp" alt="Two commits in orange, made with the wrong account. A click lists their repo, its history opens, Fix is pressed, and no orange is left">
</picture>

<sub>Before it changes a commit, PushAs asks you once. Commits you already pushed stay as they are.</sub>

</div>

**Is it safe to try?** PushAs works through normal git settings, and *No account* takes them out of a repo again. It never forces a push, and never changes a commit that is on a host already. Your SSH keys stay where they are. What you discard or delete goes to the trash, or comes back with **Undo**. There is no server, and it saves no passwords or tokens. [What it changes, exactly](#how-it-works)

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

It works with [GitHub, GitLab, Bitbucket, Azure DevOps and any other git host](#git-hosts) that takes SSH keys. You also need `git` 2.30 or newer and `ssh`. The `.deb` and `.rpm` packages install them if they are missing.

### The first time you open it

PushAs has no paid certificate from Apple or Microsoft, so your computer may warn you once.

- **macOS:** press **Done**, not *Move to Trash*. Then open **System Settings → Privacy & Security**, scroll down and press **Open Anyway**.
- **Windows:** press **More info**, then **Run anyway**.
- **AppImage:** make it runnable first with `chmod +x PushAs_*.AppImage`.

After that PushAs tells you when there is a new version, and installs it when you press **Update**.

## Use it

1. **Add account.** Pick an SSH key you have, or let PushAs create one.
2. **Connect it.** Copy the public key, add it on your git host, then press **Check connection**. PushAs shows the username your pushes will use, and asks you once if the email belongs to that same account.
3. **Add repos.** Choose the folder you keep code in and pick from what is inside, drag folders onto the window, or [clone from your git host](#clone-a-repo-or-connect-a-folder). [No git yet?](#start-a-new-project) PushAs starts it for you.
4. **Choose an account** on each repo's tag.

That's all. It works in any terminal, editor or AI agent, also while PushAs is closed. Click the name of a repo to work in it right here.

## What it does

### See your commits, and fix the wrong ones

The dots in the main window are your commits, one column per day, in the color of the account that made them. **Orange means the wrong account.** A new commit drops in by itself, about a second after you make it. Click a day to see its repos and commits, switch to **Year**, or go back in time with the arrows under the chart. Click a name under the chart to see only its repos and dots, and the big number counts just those. Each repo in the list has the same dots for its own commits.

If you haven't pushed the wrong commits yet, **Fix** in the history of the repo puts the right name and email on them. The messages, dates and files stay the same, and the commits get new IDs.

The first time, PushAs looks through every commit you ever made and tells you how many have the wrong account. It also asks about emails it doesn't know that come with your name.

### Work in a repo

Click the name of a repo. **Changes** shows what is different since the last commit, and follows along while you work in your editor. Stage whole files or single parts, write what you did, and commit. The account and email the commit gets are right above the message. **< >** opens the repo or a file in your editor; with more than one, PushAs asks once which one you use.

<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/changes-dark.webp">
  <img src="docs/changes-light.webp" alt="The window of a repo: its branches on the left, the changed files with the box to commit them in the middle, and the lines that changed on the right">
</picture>

</div>

**History** has one color per branch. Search it by message, person, day, branch, commit ID or file name, and click a commit for its files and lines. From there you can cherry-pick, revert or reset, or make a branch or tag.

<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/graph-dark.webp">
  <img src="docs/graph-light.webp" alt="The history of a repo with a line for each branch, one commit in orange and a button to fix it">
</picture>

</div>

Branches, remotes, tags and stashes are on the left of both. Double-click a branch to switch to it. The rest is in the menu next to each name: merge, rebase, rename, delete, or open a pull request on your host.

### Fetch, pull and push

Each repo in the list has a button with the number of commits that wait to be pulled or pushed, and one button fetches all repos at once. Each goes with the account of that repo. If some commits have the wrong account, you fix those first, because after a push they stay that way.

When something is in the way, the message has a button for the way out: a remote that still uses HTTPS, settings of the repo itself, a key your host doesn't know yet, or another account of yours that can push there.

### Resolve conflicts

When both sides changed the same lines, PushAs shows them one above the other. Choose **Ours**, **Theirs**, **Both** or **Neither** for each place, then **Continue**. **Abort** takes you back to how it was. It works for a pull, merge, rebase, cherry-pick, revert and stash.

<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/conflict-dark.webp">
  <img src="docs/conflict-light.webp" alt="A file that both sides changed, with buttons to take ours, theirs, both or neither">
</picture>

</div>

### Clone a repo, or connect a folder

**Add repos → Clone a repo** takes a link, or the whole `git clone` line, and gets the repo with the account you choose. Commits and pushes there use that account from then on.

<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/clone-dark.webp">
  <img src="docs/clone-light.webp" alt="The window that clones a repo, with its link, the account that gets it, the folder it goes in, and how far it is" width="640">
</picture>

</div>

Do you have the files here, and does the repo on your host have files too? Add the folder, choose **Already on GitHub** and paste the link. What you miss comes in, your own files stay, and nothing goes up until you press **Push**.

### Start a new project

**Add repos** also takes a project that has no git yet. Choose its account and press **Initialize**. The first commit is up to you. Files named like passwords and keys, such as `.env`, stay out of it, and so does what can be installed or built again, such as `node_modules`. You see the list before anything happens.

<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/start-dark.webp">
  <img src="docs/start-light.webp" alt="The window that initializes git in a folder, with its account, a switch for the first commit and the files that stay out" width="640">
</picture>

</div>

Then publish it: PushAs opens the page on your git host where you make an empty repo, sets the remote, makes the first commit if there is none, and pushes. It never asks for a password or token. A repo that has no remote yet has a button for this in the list.

### Git hosts

| | |
|---|---|
| **In the list** | GitHub, GitLab, Bitbucket, Codeberg, Gitea, SourceHut, Gitee, GitCode, Azure DevOps, AWS CodeCommit, Hugging Face, Launchpad, SourceForge, Framagit, Debian Salsa |
| **Your own server** | GitHub Enterprise, GitLab, Bitbucket Data Center, Gitea, Forgejo, Gogs, or anything else that speaks git over SSH, with its own user and port |

Some do things their own way, and PushAs knows how: it creates RSA keys for Azure DevOps and AWS, which take no others, and asks for the SSH user where a host needs one. Pull requests and new repos open on the website of your host, so PushAs needs no token.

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
- **Moved or renamed** repos, folders and SSH keys are found again by themselves. What PushAs can't find is counted at the top, and you show it the new place.
- **Removing a repo** is up to you: only the row in the list, its git too, or the whole folder. Before the last two it tells you what is pushed nowhere, and asks again.
- **Submodules** have their own account. If one isn't in the list yet, PushAs tells you and adds it with one click.
- **How it works**, in Settings, answers the common questions, each with a short animation. Press a command there to copy it. Its examples are made up, so your emails and keys are never on screen there.

## Questions

<details>
<summary><b>Do my accounts leave my computer?</b></summary>
<br>

No. PushAs has no server and saves no passwords or tokens. It remembers where an SSH key is and never copies it. When it opens, and once an hour after that, it asks GitHub which version is the latest. It connects to your git host with your key only for what you press: check, clone, fetch, pull or push.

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
- **Initialize** in a folder runs `git init`, sets the account, and writes a `.gitignore`, or adds what is missing to the one you have. If a step fails, the folder is as it was.
- **Fetch, pull, push and clone** run the same git commands you would, with the key of the account. A push goes to the remote git itself would pick, such as your fork. A pull merges, unless you told git to rebase. If both sides changed the same lines, your files are as they were until you choose to resolve it. Git would write over files it ignores, such as `.env`, so PushAs looks for those first and stops.
- **In the window of a repo**, everything is plain git too, so you can go on in a terminal at any time. Amend, rebase and reset only work on commits that no host has yet. Discarding a file moves it to the trash first.
- **Connecting a folder** adds the remote and fetches it. Without commits of your own, the folder takes over its history and only gets the files it misses. With commits, both histories are merged, and where they have nothing in common, your version of a file stays.
- **Networks that block SSH:** if port 22 is closed, PushAs uses port 443, which GitHub, GitLab and Bitbucket offer for this. That goes in the file of the account too.
- **Finding things again** works by the time a `.git`, folder or key was made, which stays the same when you move or rename it. PushAs looks around the old place and in the folders of your other repos, never through your whole disk.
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
