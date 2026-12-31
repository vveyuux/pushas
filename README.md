<div align="center">

<img src="icon.svg" alt="" width="128">

# PushAs

[![Latest version](https://img.shields.io/github/v/release/vveyuux/pushas?label=version&labelColor=2b2b30&color=c8551b)](https://github.com/vveyuux/pushas/releases/latest)
[![For macOS, Windows and Linux](https://img.shields.io/badge/for-macOS_%C2%B7_Windows_%C2%B7_Linux-55555c?labelColor=2b2b30)](#download)
[![MIT license](https://img.shields.io/badge/license-MIT-55555c?labelColor=2b2b30)](LICENSE)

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

**Is it safe to try?** PushAs works through normal git settings, and *No account* takes them out of a repo again. It writes over nothing on your host without showing you first: a force push lists every commit that would go away, and waits until you say so. Your SSH keys stay where they are. What you discard or delete goes to the trash, or comes back with **Undo**. There is no server, and it saves no passwords or tokens. [What it changes, exactly](#how-it-works)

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

It works with [GitHub, GitLab, Bitbucket, Azure DevOps and any other git host](#git-hosts) that takes SSH keys. You also need `git` 2.30 or newer and `ssh`. The `.deb` and `.rpm` packages install them if they are missing. Without git, PushAs opens with a button to get it, and goes on by itself when it's there.

### The first time you open it

PushAs has no paid certificate from Apple or Microsoft, so your computer may warn you once.

- **macOS:** press **Done**, not *Move to Trash*. Then open **System Settings → Privacy & Security**, scroll down and press **Open Anyway**.
- **Windows:** press **More info**, then **Run anyway**.
- **AppImage:** make it runnable first with `chmod +x PushAs_*.AppImage`.

After that PushAs tells you when there is a new version, and installs it when you press **Update**.

## Use it

1. **Add account.** Pick an SSH key you have, or let PushAs create one.
2. **Connect it.** Copy the public key, add it on your git host, then press **Check connection**. PushAs shows the username your pushes will use, and asks you once if the email belongs to that same account.
3. **Add repos.** Choose the folder you keep code in and pick from what is inside, where each repo shows the logo of its host, drag folders onto the window, or [clone from your git host](#clone-a-repo-or-connect-a-folder). [No git yet?](#start-a-new-project) PushAs starts it for you.
4. **Choose an account** on each repo's tag.

That's all. It works in any terminal, editor or AI agent, also while PushAs is closed. Click a repo to work in it right here.

## What it does

### See your commits, and fix the wrong ones

The dots in the main window are your commits, one column per day, in the color of the account that made them. **Orange means the wrong account.** A new commit drops in by itself, about a second after you make it. Click a day to see its repos and commits, switch to **Year**, or go back in time with the arrows under the chart. Click a name under the chart to see only its repos and dots, and the big number counts just those. Each repo in the list has the same dots for its own commits.

If you haven't pushed the wrong commits yet, **Fix** in the history of the repo puts the right name and email on them. The messages, dates and files stay the same, and the commits get new IDs.

The first time, PushAs looks through every commit you ever made and tells you how many have the wrong account. It also asks about emails it doesn't know that come with your name.

### Put your repos in groups

Give repos tags of your own, such as a client, a team, or what you do later. They are buttons with a light in them, each in a color and shade you choose: press one and only its repos are left. Drag a tag down to a repo to put it on, and drag it off to take it off. All your tags are in one window too, where you make new ones, change a name, color or shade, choose the repos of one, and drag them into your order. When there are many, the rest waits in a drawer over the list. The filter and **Ctrl or Cmd with K** find them too. Only PushAs knows your tags: nothing of them is in git.

<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/tags-dark.webp">
  <img src="docs/tags-light.webp" alt="The list of repos with tags over it. One tag is lit, and only the three repos that have it are shown">
</picture>

</div>

### Work in a repo

Click a repo, and it opens in a tab, which you can drag to another place. **Changes** shows what is different since the last commit, and follows along while you work in your editor. Stage whole files, parts or single lines, write what you did, and commit. The account and email the commit gets are right above the message, and people who wrote it with you can go on it too. A message you didn't finish is still there tomorrow. **< >** opens the repo or a file in your editor; with more than one, PushAs asks once which one you use. Did you forget something that belongs in an older commit? The small arrow next to **Change the last commit** puts it there.

<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/changes-dark.webp">
  <img src="docs/changes-light.webp" alt="The window of a repo: its branches on the left, the changed files with the box to commit them in the middle, and the lines that changed on the right">
</picture>

</div>

**History** has one color per branch. Search it by message, person, day, branch, commit ID or file name, and click a commit for its files and lines, which come below the others. From there you can cherry-pick, revert or reset (soft, mixed or hard), or make a branch or tag. Choose two commits to compare them, or see all files as they were at one of them, without switching to it.

<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/graph-dark.webp">
  <img src="docs/graph-light.webp" alt="The history of a repo with a line for each branch, one commit in orange and a button to fix it">
</picture>

</div>

Branches, remotes, tags and stashes are on the left of both. Double-click a branch to switch to it. The rest is a right click away: merge, rebase, compare, rename, delete, or open a pull request on your host. A merge shows how both lines end up first, and you choose fast-forward, a merge commit or squash. Worktrees and submodules are there too, so you can work on two branches at once in two folders.

<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/merge-dark.webp">
  <img src="docs/merge-light.webp" alt="The window that merges a branch: a drawing of both lines and the commit that brings them together, with three ways to choose from">
</picture>

</div>

**Ctrl or Cmd with K** finds everything by name: a repo, a tag, a branch, a setting, or something to do.

### Keep files out of git

Press **More** at the top of a repo, then **What stays out of git**. Everything with a light stays out. A press writes the line in `.gitignore` for you, and under the list you can write your own: the lights show at once what git makes of it. If git has a file already, it can be taken out there too, and **Undo** brings all of it back.

<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/ignore-dark.webp">
  <img src="docs/ignore-light.webp" alt="The window with a light for every file that isn't in git yet, two of them on, and the lines of .gitignore under it" width="640">
</picture>

</div>

### Tidy up commits before you push

**Tidy up commits** in the history turns each commit into a card. Drag it to another place, put it in the one below, change its message, or leave it out. Nothing changes until you press **Tidy up**, and **Undo** brings back how it was.

<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/tidy-dark.webp">
  <img src="docs/tidy-light.webp" alt="Commits as cards that can be moved, renamed or left out. One is put into another, so four become three. The two at the bottom are on the host already and are locked">
</picture>

</div>

Commits that are on your host already are locked. If you change those, a force push has to follow. PushAs then shows which commits would go away there, and only replaces what it showed you: if somebody pushed in the meantime, it stops.

### Look back

- **Who wrote each line** shows the person and the commit next to the code, and how the file was before that.
- **Search inside the code** finds the commits where a word came in or went out.
- **Find what broke it** takes you to a commit halfway between one that worked and now. Say if it works there, and after a few tries only the one that broke it is left.
- **Where you were** lists every place the repo was at, so a commit you lost with a reset or a deleted branch comes back.
- **All files** of a commit, a branch or a tag open without switching to it. Find one by name, read it, or get that version back.

<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/blame-dark.webp">
  <img src="docs/blame-light.webp" alt="A file with a colored line for each person who wrote a part of it, their name and the date next to the code">
</picture>

</div>

<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/files-dark.webp">
  <img src="docs/files-light.webp" alt="All files of a branch on the left with a field to find one by name, and the code of the chosen file on the right">
</picture>

</div>

### Fetch, pull and push

Each repo in the list has a button with the number of commits that wait to be pulled or pushed, and one button fetches all repos at once, by itself every few minutes if you like. Each goes with the account of that repo. If some commits have the wrong account, you fix those first, because after a push they stay that way.

When something is in the way, the message has a button for the way out: a remote that still uses HTTPS, settings of the repo itself, a key your host doesn't know yet, or another account of yours that can push there.

### Resolve conflicts

When both sides changed the same lines, PushAs shows them one above the other. Choose **Ours**, **Theirs**, **Both** or **Neither** for each place, or write what should be there, then **Continue**. **Abort** takes you back to how it was. It works for a pull, merge, rebase, cherry-pick, revert and stash.

<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/conflict-dark.webp">
  <img src="docs/conflict-light.webp" alt="A file that both sides changed, with buttons to take ours, theirs, both or neither">
</picture>

</div>

### Clone a repo, or connect a folder

**Add repos → Clone a repo** takes a link, or the whole `git clone` line, and gets the repo with the account you choose. Commits and pushes there use that account from then on. A big repo can come without its old files, or with only its newest commits, and you can keep only the folders you work in on this computer.

<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/clone-dark.webp">
  <img src="docs/clone-light.webp" alt="The window that clones a repo, with its link, the account that gets it, the folder it goes in, and how far it is" width="640">
</picture>

</div>

Do you have the files here, and does the repo on your host have files too? Add the folder, choose **Already on GitHub** and paste the link. What you miss comes in, your own files stay, and nothing goes up until you press **Push**.

### Start a new project

**Add repos** also takes a project that has no git yet. Choose its account and press **Initialize**. The first commit is up to you. Files named like passwords and keys, such as `.env`, stay out of it, and so does what can be installed or built again, such as `node_modules`. You see the list before anything happens, and can change it before the first push.

<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/start-dark.webp">
  <img src="docs/start-light.webp" alt="The window that initializes git in a folder, with its account, a switch for the first commit and the files that stay out" width="640">
</picture>

</div>

Then publish it with any of your accounts, to the host of that account: PushAs opens the page there where you make an empty repo, sets the remote, makes the first commit if there is none, and pushes. It never asks for a password or token. A repo that has no remote yet has a button for this in the list.

### Git hosts

| | |
|---|---|
| **In the list** | GitHub, GitLab, Bitbucket, Codeberg, Gitea, SourceHut, Gitee, GitCode, Azure DevOps, AWS CodeCommit, Hugging Face, Launchpad, SourceForge, Framagit, Debian Salsa |
| **Your own server** | GitHub Enterprise, GitLab, Bitbucket Data Center, Gitea, Forgejo, Gogs, or anything else that speaks git over SSH, with its own user and port |

Some do things their own way, and PushAs knows how: it creates RSA keys for Azure DevOps and AWS, which take no others, and asks for the SSH user where a host needs one. Pull requests and new repos open on the website of your host, so PushAs needs no token.

### Sign your commits

Anyone can write your name and email on a commit. A signature is made with your key, so nobody else can make it, and your git host can show that the commit is really yours.

Click an account, press **Signature** and turn it on. Git then signs every new commit of that account with the SSH key it already has, in any terminal, editor or AI agent. If you have a GPG key, choose **GPG** there instead. PushAs tries the key first, so a key that can't sign never gets in the way of a commit.

<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/sign-dark.webp">
  <img src="docs/sign-light.webp" alt="The Signature window: a commit on paper with the seal of the Work account on it, and the switch to sign every commit" width="560">
</picture>

</div>

| | |
|---|---|
| **GitHub** | Wants the same key a second time, as a *Signing Key*. PushAs copies it, opens the page, and checks when you are done. |
| **GitLab, Bitbucket** | Use the key they have. |
| **Codeberg, Gitea, Forgejo** | Want you to press *Verify* next to the key once. |
| **With a GPG key** | All of them want its public half once. PushAs copies it and opens the page. |

A seal in the history shows whose key a commit was signed with, and warns when it belongs to another account. You also hear about it when git signs the commits of a repo with the wrong key, which happens when you set up one key for the whole computer.

### One account for a whole folder

Give a folder an account, and every repo in it uses that account, also the ones you clone later. A repo with its own account keeps it. You can also make git refuse commits in repos that have no account yet.

<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/auto-dark.webp">
  <img src="docs/auto-light.webp" alt="The Automatic accounts window with three folders, each with its own account" width="640">
</picture>

</div>

### Make it yours

PushAs looks like a piece of hi-fi gear: real keys, glass lamps and dot-matrix displays, with the calm and motion of a modern app. We call it [Hi-Fi Skeuomorphism](DESIGN.md).

Your repos as rows, as cards, or grouped by owner, sorted by name, last commit or tag, or dragged into your own order. Light or dark, six backgrounds, an app color that changes with each song, nine app icons, three sound styles, a record player with six lo-fi records, English or Thai. The layouts and the order are above the list, and the rest is in **Settings**, the last button in the dock.

<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/look-dark.webp">
  <img src="docs/look-light.webp" alt="The Appearance window with app icons, backgrounds, theme and language" width="640">
</picture>

</div>

### And also

- **The menu bar** of a Mac shows when a commit can still be fixed, and changes the account of a repo right there.
- **In the terminal**, `pushas .` opens the repo of that folder here. Turn it on in **Settings**. **Terminal** at the top of a repo opens yours in its folder.
- **Another computer** gets your accounts and their folders from one file. Your SSH keys never go along: each account gets a new one there.
- **Patches** save a change in a file to send, and take one in from somebody else.
- **Big files** go into Git LFS with a right click, and you can lock one while you work on it, so everyone sees that it's yours. This needs Git LFS on your computer.
- **Storage** shows how much disk space each project takes, and how much of that is git history, dependencies and builds. It only reads sizes and never deletes anything.
- **Moved or renamed** repos, folders and SSH keys are found again by themselves. What PushAs can't find is counted at the top, and you show it the new place.
- **Removing a repo** is up to you: only the row in the list, its git too, or the whole folder. Before the last two it tells you what is pushed nowhere, and asks again.
- **Submodules** have their own account. If one isn't in the list yet, PushAs tells you and adds it with one click.
- **Something wrong?** *Report a problem* in Settings opens a page on GitHub with the error, without your names, emails, repos and folders. You see all of it first.
- **How it works**, in Settings, answers the common questions, each with a short animation. Press a command there to copy it. Its examples are made up, so your emails and keys are never on screen there.

## Questions

<details>
<summary><b>Do my accounts leave my computer?</b></summary>
<br>

No. PushAs has no server and saves no passwords or tokens. It remembers where an SSH key is and never copies it. When it opens, and once an hour after that, it asks GitHub which version is the latest. It connects to your git host with your key only for what you press: check, clone, fetch, pull or push. If you turn on fetching by itself, that goes on while PushAs is open. In a repo with Git LFS it also asks who locked a file, and in one you cloned without its old files, git gets those when you look at them. When you ask if GitHub has your signing key, it looks at the public list of your GitHub user, without logging in.

</details>

<details>
<summary><b>Do I have to sign my commits?</b></summary>
<br>

No. Commits and pushes work the same without it, except in repos that only take signed commits. A key you added to push with, or that `gh` added for you, doesn't sign anything by itself: it opens the door to a repo, and a signature is on each commit.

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
- **An account that signs** also has `gpg.format`, `gpg.ssh.program`, `user.signingkey`, `commit.gpgsign` and `tag.forceSignAnnotated` in that file. Turned off, PushAs writes nothing about signatures, so what you set up yourself still counts. With a GPG key, `gpg.format` is `openpgp` and git uses the GnuPG on your computer. Signing with SSH needs git 2.34 or newer.
- **A repo with an account** gets one `include.path` line in its `.git/config`. *No account* removes that line and leaves the rest of the file as it was. Worktrees use the account of the repo they belong to.
- **Automatic accounts** are `includeIf` rules in one file in that same folder. Your global `.gitconfig` gets a single `include.path` line for it, which goes away when you turn everything off.
- **Initialize** in a folder runs `git init`, sets the account, and writes a `.gitignore`, or adds what is missing to the one you have. If a step fails, the folder is as it was.
- **Fetch, pull, push and clone** run the same git commands you would, with the key of the account. A push goes to the remote git itself would pick, such as your fork. A pull merges, unless you told git to rebase. If both sides changed the same lines, your files are as they were until you choose to resolve it. Git would write over files it ignores, such as `.env`, so PushAs looks for those first and stops.
- **In the window of a repo**, everything is plain git too, so you can go on in a terminal at any time. Tidying up is an interactive rebase, folders you leave out are `git sparse-checkout`, and big files and locks are `git lfs`. Before anything changes a commit that a host has, PushAs asks, and a force push is always `--force-with-lease` for the exact commit you saw. Discarding a file moves it to the trash first.
- **Finding what broke it** is `git bisect`, and **Where you were** is the reflog of git, which keeps lost commits for 30 days or more.
- **`pushas`** in the terminal is a small file in a folder of your own, such as `~/.local/bin`. PushAs never changes the settings of your shell, and turned off, the file is gone.
- **Connecting a folder** adds the remote and fetches it. Without commits of your own, the folder takes over its history and only gets the files it misses. With commits, both histories are merged, and where they have nothing in common, your version of a file stays.
- **Networks that block SSH:** if port 22 is closed, PushAs uses port 443, which GitHub, GitLab and Bitbucket offer for this. That goes in the file of the account too, until the round button on its card finds port 22 open again.
- **Finding things again** works by the time a `.git`, folder or key was made, which stays the same when you move or rename it. PushAs looks around the old place and in the folders of your other repos, never through your whole disk.
- **New commits** show up because PushAs looks once a second if a branch file in your repos changed, only while its window is open. It reads the history again only for the repo that did.

## Develop

Needs Node 22, pnpm, Rust and the [Tauri system packages](https://tauri.app/start/prerequisites/).

```sh
pnpm install
pnpm tauri dev
```

Before a pull request, run `pnpm check`, `pnpm test` and `cargo test` in `src-tauri`. On a Mac, `pnpm screens` opens every window in three sizes and both languages, with a mock in the place of Rust, and checks what is in it. `pnpm screens tidy` runs only one of them.

How things look, move and sound, and why, is in [DESIGN.md](DESIGN.md).

## Credits

Git host logos come from [Simple Icons](https://simpleicons.org) (CC0). They stay trademarks of their owners.

The records are lo-fi songs by [HoliznaCC0](https://freemusicarchive.org/music/holiznacc0/) (CC0).

## License

[MIT](LICENSE)
