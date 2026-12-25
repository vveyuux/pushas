# PushAs

Give each git repo an account. Git then commits and pushes as that account from any terminal or editor, whether PushAs is open or not.

Runs on macOS, Windows and Linux. Needs `git` 2.30 or newer and `ssh`.

## Use it

1. **Add account.** Pick an SSH key you have, or let PushAs create one.
2. **Connect it.** Copy the public key, add it on your git host, then press *Check connection*. The host answers with the username your pushes will use. It can't say who owns the email on your commits, so PushAs asks you to compare that once and marks the account orange until you do.
3. **Add folder.** Choose the folder you keep code in. PushAs shows the repos it finds, submodules too, grouped by folder, and you pick which to add.
4. **Choose an account** on each repo's tag.

**Automatic accounts**, in Settings, gives a whole folder an account. Every repo in it uses that account, also the ones you clone later, and those show up in the list by themselves. A repo with its own account keeps it. There you can also make git refuse commits in repos that have no account yet.

The dots under the list are your commits, one column per day, in the color of the account that made them. Orange dots were committed as one of your other accounts. Commits by anyone else are not counted. Switch to **Year** for one square per day, in the color of the account you used most, with an orange mark if some commits were wrong.

**Click a day** to see which repos you worked on and each commit. Click a repo there, or the branch icon in the list, for its **git graph**: one color per branch, teammates' commits as rings, orange for a wrong account. Click a commit for its description and files. Search by message, description, person, day, branch, commit ID or file name, or show only the current branch.

When a repo has commits with the wrong account that you haven't pushed, its git graph has a **Fix** button. It puts the right name and email on them. Messages, dates and files stay the same, the commits get new IDs, and pushed commits are never touched.

**Storage** shows how much disk space each project takes, and how much of that is git history, dependencies and builds. It only reads sizes and never deletes anything.

**Appearance** sets the theme, the background, the app icon and the language, English or Thai. The theme follows your computer until you change it. The icon you pick shows only while PushAs is open.

These are in **Settings**, the last button in the dock, together with the sound and the opening screen.

**How it works**, also in Settings, answers the common questions with your own repos as the example.

## Submodules, agents and gh

- A submodule is its own repo with its own account. When a listed repo has submodules that aren't listed, PushAs says so under it and adds them with one click. Worktrees use the account of the repo they belong to.
- AI agents need no setup. They run git, and git reads the account from the repo.
- `gh` commands use the account signed in to `gh`, not the one on the repo. Change it with `gh auth switch`.

## How it works

Each account is a small gitconfig file in the PushAs settings folder. It sets `user.name`, `user.email` and `core.sshCommand`, and sends `https://` remotes on that host over SSH. Assigning a repo adds one `include.path` line to its `.git/config`. Choosing *No account* removes that line and leaves the rest of the file as it was.

Automatic accounts are `includeIf` rules in one file in that same folder. Your global `.gitconfig` gets a single `include.path` line for it, which goes away when you turn everything off.

Before you uninstall PushAs, set repos to *No account* and turn off automatic accounts. If the settings folder disappears, git skips the missing file and uses your global identity.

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
