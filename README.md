<div align="center">

<img src="icon.svg" alt="" width="128">

# PushAs

**The right git account in every repo, without switching.**

Work, personal and open source on one computer. Choose an account for each repo once,<br>and git commits and pushes as that account from then on.

[**Download**](#download) · [Use it](#use-it) · [What it does](#what-it-does) · [Questions](#questions) · [How it works](#how-it-works)

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/main-dark.webp">
  <img src="docs/main-light.webp" alt="PushAs showing a list of repos, each with its account, and the commits of the last 30 days as colored dots">
</picture>

</div>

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

### One account for a whole folder

Give a folder an account, and every repo in it uses that account, also the ones you clone later. A repo with its own account keeps it. You can also make git refuse commits in repos that have no account yet.

<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/auto-dark.webp">
  <img src="docs/auto-light.webp" alt="The Automatic accounts window with three folders, each with its own account" width="640">
</picture>

</div>

### See your commits, and fix the wrong ones

The dots in the main window are your commits, one column per day, in the color of the account that made them. **Orange means the wrong account.** Click a day to see its repos and commits, or switch to **Year**.

Every repo has a git graph with one color per branch. Search it by message, person, day, branch, commit ID or file name. If you haven't pushed the wrong commits yet, **Fix** puts the right name and email on them. The messages, dates and files stay the same, and the commits get new IDs.

<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/graph-dark.webp">
  <img src="docs/graph-light.webp" alt="The git graph of a repo, with one commit in orange and a button to fix it">
</picture>

</div>

### Make it yours

Light or dark, six backgrounds, nine app icons, English or Thai. All of it is in **Settings**, the last button in the dock.

<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/look-dark.webp">
  <img src="docs/look-light.webp" alt="The Appearance window with app icons, backgrounds, theme and language" width="640">
</picture>

</div>

### And also

- **Storage** shows how much disk space each project takes, and how much of that is git history, dependencies and builds. It only reads sizes and never deletes anything.
- **Submodules** have their own account. If one isn't in the list yet, PushAs tells you and adds it with one click.
- **How it works**, in Settings, answers the common questions with your own repos as the example.

## Questions

<details>
<summary><b>Do my accounts leave my computer?</b></summary>
<br>

No. PushAs has no server and saves no passwords or tokens. It remembers where an SSH key is and never copies it. When it opens, it asks GitHub which version is the latest. **Check connection** connects to your git host with your key.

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

## Develop

Needs Node 22, pnpm, Rust and the [Tauri system packages](https://tauri.app/start/prerequisites/).

```sh
pnpm install
pnpm tauri dev
pnpm check
cd src-tauri && cargo test
pnpm tauri build
```

Every text goes through `t()` in `src/i18n.svelte.ts`. `pnpm check` fails when `src/th.ts` has no Thai for it. Messages from Rust are matched in `answers` in the same file, which nothing checks, so add new ones there by hand. The long texts of *How it works* are in `src/help.ts`.

`.github/workflows/build.yml` tests and builds installers on all three systems. They are not code signed.

### Release

`.github/workflows/release.yml` builds a draft release when you push a tag that matches `version` in `src-tauri/tauri.conf.json`, like `v0.2.0`. First raise the version there, in `package.json` and in `src-tauri/Cargo.toml`, and write what changed in `src/changes.ts`, which is the *What's new* window. `pnpm test` fails when they differ. Once you publish it, PushAs offers it as an update the next time it opens. That needs a public repo, because the app reads the release without signing in.

Add these secrets to the repo on GitHub:

- `TAURI_SIGNING_PRIVATE_KEY`: the key that belongs to `pubkey` in `tauri.conf.json`. Keep a copy. Without it, nobody who has the app can get another update.
- `APPLE_CERTIFICATE` (the `.p12` file in base64), `APPLE_CERTIFICATE_PASSWORD`, `APPLE_SIGNING_IDENTITY`, `APPLE_ID`, `APPLE_PASSWORD` (an app password) and `APPLE_TEAM_ID`: optional, from a paid Apple Developer account. Without them macOS warns people who download the app.

## Credits

Git host logos come from [Simple Icons](https://simpleicons.org) (CC0). They stay trademarks of their owners.

## License

[MIT](LICENSE)
