# PushAs

Give each git repo an account. Git then commits and pushes as that account from any terminal or editor, whether PushAs is open or not.

Runs on macOS, Windows and Linux. Needs `git` 2.30 or newer and `ssh`.

## Use it

1. **Add account.** Pick an SSH key you have, or let PushAs create one.
2. **Connect it.** Copy the public key, add it on your git host, then press *Check connection*. The host answers with the username your pushes will use. It can't say who owns the email on your commits, so PushAs asks you to compare that once and marks the account orange until you do.
3. **Add folder.** Choose the folder you keep code in. PushAs shows the repos it finds, submodules too, grouped by folder, and you pick which to add.
4. **Choose an account** on each repo's tag.

The dots under the list are your commits, one column per day, in the color of the account that made them. Orange dots were committed as one of your other accounts. Commits by anyone else are not counted. Switch to **Year** for one square per day, in the color of the account you used most, with an orange mark if some commits were wrong.

**Click a day** to see which repos you worked on and each commit. Click a repo there, or the branch icon in the list, for its **git graph**: one color per branch, teammates' commits as rings, orange for a wrong account. Click a commit for its description and files. Search by message, description, person, day, branch, commit ID or file name, or show only the current branch.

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

Before you uninstall PushAs, set repos to *No account*. If the settings folder disappears, git skips the missing file and uses your global identity.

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

## Credits

Git host logos come from [Simple Icons](https://simpleicons.org) (CC0). They stay trademarks of their owners.
