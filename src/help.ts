import type { Language } from './i18n.svelte'

/** `code` between backticks. `group` is the heading above the first topic of a group. The scene for each id is in scenes. */
export type Topic = { id: string; group?: string; name: string; text: string[] }

export const help: Record<Language, Topic[]> = {
  en: [
    {
      id: 'start',
      group: 'Getting started',
      name: 'Start here',
      text: [
        'Choose an account for a repo once. Every commit and push there uses it from then on.',
        'Add an account, connect its key, add the folder you keep code in, and choose. After that there is nothing to switch. Drag the cards of your accounts into the order you like, or hold Alt and press an arrow.',
        'The account is saved in the repo itself, so it works while PushAs is closed. Remotes that start with https:// go over SSH from then on.',
        "A repo without one uses this computer's default email, and the list shows which. Assign all gives every listed repo without one the same account, and asks you first.",
      ],
    },
    {
      id: 'begin',
      name: 'Start a new project',
      text: [
        'Press Add repos, then Folder on this computer, and choose a project that has no git yet. Choose its account and press Initialize. The first commit is up to you: turn it on, or let PushAs make it with the first push.',
        "Files named like passwords and keys, such as `.env`, stay out, and so does what can be installed or built again, such as `node_modules`. The window lists them before anything happens, and before the first push you can choose others. PushAs doesn't look for passwords inside other files.",
        'To publish it, choose the account, make an empty repo on its host, then press Push. The repo goes to the host of the account, on GitHub, GitLab, Bitbucket, your own server or another one. On GitHub the form is filled in already, as a private repo. A repo that has no remote yet has a button for this in the list.',
      ],
    },
    {
      id: 'clone',
      name: 'Add or clone a repo',
      text: [
        'Press Add repos. For what is on this computer, choose a folder. Open the folders in it to pick single repos, or take all of them with the round button. Each repo shows the logo and the name of its host, or says that it has none yet. You can also drag folders onto the window.',
        "For a repo that isn't here yet, choose Clone a repo. Paste its link from any git host, or the whole `git clone` line, then check the account and the place it goes. Commits and pushes there use that account from then on.",
        'If there is a folder with that name already, PushAs offers to connect that one instead.',
      ],
    },
    {
      id: 'part',
      name: 'Only a part of a big repo',
      text: [
        'Some repos take long to clone. Under What comes along, choose Without old files: you get every commit, and git gets an old file once you look at it. Only the newest is the quickest, with one commit of each branch. Get the older ones, at the end of History, gets the rest.',
        'When many projects are in one repo, keep only the folders you work in. Press More at the top of the repo, then Folders on this computer.',
        'The other folders stay in git and on the host. What you changed in them, or what git ignores, such as `.env`, stays on this computer.',
      ],
    },
    {
      id: 'join',
      name: 'Connect a folder to a remote',
      text: [
        'You have the files here, and the repo on your host has files too. Add the folder, or press the publish button on its row, choose Already on GitHub and paste the link.',
        'What you miss comes in. Where both have the same file, yours stays, and theirs is still in the history.',
        'Nothing goes up until you press Push. If you and someone else changed the same lines, your files stay as they were. Press Resolve it here to choose what stays.',
      ],
    },
    {
      id: 'hosts',
      name: 'Git hosts',
      text: [
        'GitHub, GitLab, Bitbucket, Codeberg, Gitea, Azure DevOps, AWS CodeCommit, Hugging Face and more are in the list when you add an account. For a server of your own, choose Other host and type its name, with its port if it has one, as in `git.example.com:7999`.',
        'Some hosts want to know more. Launchpad and SourceForge need your name there, and AWS the ID it gives your key. The form asks for it. Azure DevOps and AWS only take RSA keys, so that is what PushAs creates for them.',
        "Azure DevOps lets every key in, and only checks it when you open a repo. So PushAs can't promise that yours works until you clone or fetch one.",
        'All of it goes over SSH. Pull requests and new repos open on the website of your host, so PushAs never needs a password or token.',
      ],
    },
    {
      id: 'auto',
      name: 'Automatic accounts',
      text: [
        'Give a whole folder an account. Every repo in it uses that account. One you clone there later is ready right away and shows up by itself.',
        'A repo with its own account keeps it. Choose Same as its folder on its tag to go back.',
        'There you can also make git refuse commits in repos without an account. Git then says `empty ident name`.',
        'For new repos anywhere else, press Add repos and choose the same folder again. PushAs looks four folders deep.',
      ],
    },
    {
      id: 'agents',
      name: 'AI agents and editors',
      text: [
        'Nothing to set up. Anything that runs git gets the account of the repo it is in.',
        'Only a tool that sets its own identity wins over PushAs, with `git -c user.email=…` or `GIT_SSH_COMMAND`. Tell your agent not to. `git config user.email` shows who it will commit as.',
      ],
    },
    {
      id: 'submodules',
      name: 'Submodules and monorepos',
      text: [
        "A submodule has its own account. If one isn't listed yet, PushAs says so under the main repo and adds it with one click. In the window of the main repo they are on the left, with a button that brings each to the commit the repo wants.",
        'A worktree uses the account of its repo. A monorepo with a single .git folder has one account for everything in it.',
      ],
    },
    {
      id: 'tags',
      name: 'Tags for your repos',
      text: [
        'Tags put repos together: a client, a team, or what you do later. They are buttons with a light in them, over the list. Press one and you see only its repos. Press it again to see all.',
        'Drag a tag down to a repo to put it on. To take it off, drag it off the repo and let go: its light goes out. Let go over another repo and it goes there. Escape puts it back.',
        'For all tags of one repo, press the small tag beside its owner, or right-click it and choose Tags. Those that are on burn on the screen. Press one below it and it flies up, or type a new name.',
        'The plus over the list opens the window with all your tags, ready for a new one: type a name, choose a color and shade, and it flies to its place. Press one there to change its name, color and shade, to choose its repos, or to remove it. A right click on a tag gets you there too.',
        'Drag tags to put them in your order, in every window and over the list. With many of them, the rest is in a drawer: press the number beside them. A repo shows its first three. Filter repos and Ctrl or Cmd with K find tags too.',
        'Tags are only in PushAs on this computer. Git and your host know nothing of them. They stay with a repo when you move its folder, and when you take it off the list and add it again.',
      ],
    },
    {
      id: 'remove',
      name: 'Remove a repo',
      text: [
        'Press the cross on its row and choose how much goes: only the row here, its git too, or the whole folder.',
        'If only the row goes, the repo stops using its account, and nothing of PushAs stays in it. In a folder of Automatic accounts it uses the account of that folder. Add it again, and it has the account it had before.',
        'For the last two PushAs asks again, and first counts the commits that are pushed nowhere and the files you have not committed. Everything goes to the trash of your computer, so you can still take it back.',
        'Git from the trash is called `shop.git`. Put it back in the folder and call it `.git`.',
      ],
    },
    {
      id: 'tour',
      group: 'In a repo',
      name: 'Find your way in a repo',
      text: [
        'Click a repo, and it opens in a tab. Repos at the top left brings you back to the list. Every repo you opened stays as you left it. Drag a tab to another place, or hold Alt and press an arrow. Ctrl or Cmd with W closes a tab, and Ctrl with Tab goes to the next one.',
        'On the left is everything with a name: branches, remotes, tags, stashes and worktrees. Click one to see it in the history, double-click a branch to switch to it, and right-click for all you can do with it.',
        'History has the commits on top, and the one you choose below them, with its files and lines. Drag the line between the two to give one more room. Double-click it, and both are as big again.',
      ],
    },
    {
      id: 'changes',
      name: 'Changes and commits',
      text: [
        'Click a repo. Changes lists every file that is different from the last commit, and follows along while you work in your editor. Click a file to see what changed in it.',
        'The button with < > opens the repo or the file in your editor. If you have more than one, PushAs asks once which one you use. Settings, Editor changes it, to any app you like.',
        'The plus stages a whole file, or only one part of it. When nothing is staged, the button takes everything. The account and email this commit gets are right above the message.',
        'Discard sends the file as it is now to the trash of your computer, so you can still get it back. Change the last commit is there too. After a push it asks first, because then you have to force push.',
        'If a check of the repo stops your commit, the message says why. Commit without the check does it anyway, only this one time. What you typed so far stays, also when you close PushAs before you commit.',
        'With the keyboard, the arrows go through the files, the space bar stages one, and Ctrl or Cmd with Enter commits.',
      ],
    },
    {
      id: 'pieces',
      name: 'Lines, and many files',
      text: [
        'Click the line number of a change, or drag over a few. The plus then stages only those lines, and the arrow discards only those.',
        'Hold Ctrl or Cmd and click to choose more files, or Shift for all in between. A small tray comes up, where you stage, discard or stash just those. With a right click you can also put a file, a folder or a kind of file in `.gitignore`.',
        'The three dots above a file show old and new side by side, or hide changes that are only spaces.',
        'Did somebody write it with you? The button next to Commit puts them on the commit, and your git host shows both of you. If the repo has a commit template, the message begins with it.',
      ],
    },
    {
      id: 'ignore',
      name: 'What stays out of git',
      text: [
        'Passwords, and what can be built again, have no place in git. Press More at the top of a repo, then What stays out of git. Press what should stay out, and its light goes on.',
        'Under it are the lines of `.gitignore`. A press writes one for you, and you can write your own, such as `*.log` for every file that ends like that. The lights show at once what git makes of them. Nothing is saved until you press Save.',
        'When git has a file already, a line alone changes nothing. The window tells you, and can take it out of git too. It stays on this computer, but others lose it when they pull. Undo brings everything back.',
      ],
    },
    {
      id: 'push',
      name: 'Fetch, pull and push',
      text: [
        'Fetch asks the host what is new, and changes no files. Branches somebody deleted there go from your list too. The round arrows above the list do it for every repo at once, and the small arrow next to them lets PushAs do it by itself every few minutes. The number on Pull or Push says how many commits are waiting. Each repo goes with its own account.',
        'Commits with the wrong account come first: fix them, then push, because after that they stay that way. A push writes over nothing on the host. Only a force push does, and that shows you first what would go.',
        "Pull writes over nothing of yours. That goes for files git doesn't know too, such as `.env`: PushAs stops, and tells you which one to rename first. If both sides changed the same lines, press Resolve it here. The small arrow next to Pull chooses between merge and rebase.",
        'If the host says no, the message has a button for the way out, such as another account of yours that can push there. When your branch follows one with another name, you choose which of the two gets the push.',
      ],
    },
    {
      id: 'force',
      name: 'Force push',
      text: [
        'After you tidy up or rebase commits you had pushed, your host still has the old ones. A normal push is refused then, so PushAs shows what a force push would do.',
        'You see every commit that would go away on the host, first the ones that are only there. Nothing happens until you say that you know. In the same window you can pull instead.',
        'A force push only replaces what you saw. If somebody pushed in the meantime, it stops and shows you the new list. Undo in the message puts the old commits back on the host.',
      ],
    },
    {
      id: 'branch',
      name: 'Branches and tags',
      text: [
        'The branches, remotes and tags of a repo are on the left of its window. In a small window, press the name of the branch at the top. Double-click a branch to switch to it.',
        'The three dots next to a name, or a right click, show what you can do with it: merge, rebase, rename, delete, push a tag, or open a pull request on your host.',
        "What you changed comes along when you switch. If it can't, PushAs offers to stash it first.",
        'If a rebase would change commits your host has, PushAs asks first. Before you delete a branch, PushAs says how many commits only it has, and Undo in the message brings it back. Clean up branches finds the ones that are merged or gone on the host, and deletes them in one go.',
      ],
    },
    {
      id: 'merge',
      name: 'Merge in three ways',
      text: [
        'In the menu of a branch, choose Merge into the one you are on. You see how both lines end up before anything happens, and Enter is enough for the usual way.',
        'Fast-forward only moves your branch ahead, when it has no commits of its own. A merge commit goes on top, so you still see later that this was a branch. Squash makes one new commit of it all. Its message is filled in, with everyone who wrote a part.',
        'PushAs remembers per repo which one you use. Undo in the message takes a merge back.',
      ],
    },
    {
      id: 'stash',
      name: 'Stashes',
      text: [
        'A stash puts everything you changed aside, new files too, and your files are as in the last commit again. Press Stash at the top of the repo, and give it a name if you like.',
        'Click a stash on the left to see what is in it. Pop puts it back and takes it off the list. Apply puts it back and keeps it.',
        'If you drop the wrong one, press Undo in the message.',
      ],
    },
    {
      id: 'clash',
      name: 'Conflicts',
      text: [
        "When both sides changed the same lines, git can't choose for you. It happens in a merge, rebase, cherry-pick, revert, pull or stash. PushAs shows both, one above the other, with the name of the branch each is from.",
        'Choose Ours, Theirs, Both or Neither for every place, or press Write it and type what should be there. Or change the file in your editor, then press Mark as resolved. You can look at another file in between, and what you chose stays.',
        'Take all of ours or theirs does a whole file at once. If you changed that file yourself, yours goes to the trash of your computer first.',
        'When all files are done, press Continue. Abort takes you back to how it was before it began.',
      ],
    },
    {
      id: 'graph',
      name: 'History',
      text: [
        "Click a repo's dots in the list, or History in its window. Here a color is a branch, but orange still means the wrong account. A ring is a commit by someone else. The logo of your host in the label of a branch means that it is at the same commit there.",
        'Click a commit for its description and files, and a file to see what changed in it. A right click has the rest: switch to it, a new branch or tag there, cherry-pick, revert, and reset.',
        'Hold Ctrl or Cmd and click to choose more than one. Then you can compare two of them, or cherry-pick them all. To compare a branch with the one you are on, use the three dots next to its name.',
        'Search finds messages, people, branches, commit IDs, days like `2026-12-25`, and files like `App.svelte` or `src/`. It looks through the commits it has read, 3,000 at a time. Search older commits goes further back.',
      ],
    },
    {
      id: 'tidy',
      name: 'Tidy up commits',
      text: [
        'Press Tidy up commits in History, and each commit is a card. Drag it to another place, put it in the one below, change its message, or leave it out.',
        'Nothing changes until you press Tidy up. After that, Undo in the message brings back how it was.',
        'Commits your host has already are locked. You can unlock them, but then you have to force push, and everybody who has them has to get yours.',
      ],
    },
    {
      id: 'into',
      name: 'Add to an older commit',
      text: [
        'You forgot something that belongs in a commit from before. Stage it, and press the small arrow next to Change the last commit. Choose the commit: those that changed the same files are on top. If nothing is staged, all of your changes go in.',
        'Only that commit gets the change. The ones after it do the same as before, but have new IDs. In History, it is in the menu of a commit too.',
        "If the change doesn't fit there, you choose what stays, as in any conflict. Undo in the message brings back how it was. For commits your host has already, PushAs asks first.",
      ],
    },
    {
      id: 'reset',
      name: 'Reset: soft, mixed or hard',
      text: [
        'In History, right-click the commit you want to go back to and choose Reset to here. The commits after it come off the branch, and you choose what happens to the changes in them.',
        'Soft keeps them staged, ready for one new commit. Mixed keeps them in your files, not staged. Hard puts your files back to how they were. What you changed since the last commit goes to the trash of your computer then.',
        'Undo in the message brings all of it back. Commits your host has already stay there until you force push. When others have them too, Revert is safer: it adds a commit that takes the change back.',
      ],
    },
    {
      id: 'files',
      name: 'All files of a commit',
      text: [
        'See the whole project as it was at a commit, without switching to it. Choose All files at this point in the menu of a commit, a branch or a tag.',
        'Open the folders, or type a part of the name. You can read a file, copy it, see who wrote each line, or get that version of it back.',
        'For the files as they are in the commit you are on now, press More at the top of a repo, then All files.',
      ],
    },
    {
      id: 'blame',
      name: 'Look back in the code',
      text: [
        'Who wrote each line, in the three dots above a file, shows the person and the commit next to the code. From there you can see the file as it was before that change, and go back as far as you like.',
        'The button with < > in the search of History looks inside the code. Type a word, and it finds the commits where that came in or went out. The history of a single file goes on when the file had another name.',
        'Is an old version the one you want? Get this version back does that for one file. What you had there goes to the trash of your computer first.',
      ],
    },
    {
      id: 'hunt',
      name: 'Find what broke it',
      text: [
        "It worked last week, and now it doesn't. In History, right-click a commit that still worked and choose Bisect: find what broke it after this.",
        'PushAs puts your files at a commit halfway. Try it, then press Works or Broken. Every answer leaves half of the commits, so with 100 of them you try about 7.',
        'At the end you see the commit that broke it. Go back takes you to where you were.',
      ],
    },
    {
      id: 'places',
      name: 'Get a lost commit back',
      text: [
        'Commits you lost with a reset or a deleted branch are still on this computer for some weeks. Press More at the top of a repo, then Where you were.',
        'It lists every place this repo was at. Lost shows only the commits that are in no branch any more.',
        'New branch here gets one back and changes nothing else. You can also move the branch you are on back to that place.',
      ],
    },
    {
      id: 'trees',
      name: 'Two branches at once',
      text: [
        'A worktree is one more folder of the same repo, with another branch in it. Fix something there, and leave what you are doing here as it is.',
        "Press the plus next to Worktrees on the left. The new folder comes next to the one of the repo and uses the same account. What git ignores, such as `.env`, doesn't come along.",
        'Remove folder in its menu moves it to the trash of your computer. The branch stays.',
      ],
    },
    {
      id: 'patch',
      name: 'Patches',
      text: [
        "A patch is a change in a file, to send by mail or chat when you can't push. Save commits as one from their menu in History, or what you just changed from More at the top.",
        "Take in a patch is under More too. Commits come in with the name of the person who wrote them. If a patch doesn't fit, you choose what stays, as in any conflict.",
      ],
    },
    {
      id: 'big',
      name: 'Big files and locks',
      text: [
        'Git keeps every version of a file, so films and designs make a repo slow. Git LFS keeps those next to it. Right-click such a file under Changes and choose Keep it in Git LFS. That goes for all files that end like it, from the next commit on. Older commits stay as they are.',
        'Nobody can merge two versions of a picture. So lock a file while you work on it, with the lock under All files or a right click under Changes. Everyone who uses Git LFS sees that it is yours. Locked files on the left lists who has which one.',
        "In the changes, a file in Git LFS has a mark and its real size. If this computer doesn't have Git LFS yet, there is a button to get it.",
      ],
    },
    {
      id: 'orange',
      group: 'The right account',
      name: 'Dots and colors',
      text: [
        "Each dot is a commit and each column a day, in the color of the account that made it. Orange is worth a look: a wrong account, no account, or an email you haven't confirmed.",
        'New commits drop in by themselves. Click a day for its commits, or a name under the chart to see only that account. The arrows go back in time, and the dates between them bring you back to today.',
        "On a very busy day, one dot stands for a few commits. In Year, a square has the color of the account you used most, and an orange mark means some were wrong. Teammates' commits aren't counted.",
      ],
    },
    {
      id: 'fix',
      name: 'Fix a wrong commit',
      text: [
        "Press Fix in the History of the repo. It puts the right name and email on commits you haven't pushed. The ones you pushed stay, because teammates may have them. So do those with a tag, until you take the tag off.",
        'Messages, dates and files stay the same, but the commits get new IDs. `git reflog main` still lists the old ones.',
        "A commit is wrong when its email isn't the one of the account its repo has now. Check every commit looks through all of them again, and asks again about emails it doesn't know.",
      ],
    },
    {
      id: 'email',
      name: 'Keys and emails',
      text: [
        'The key decides who pushes. The email decides whose commit it is. A connection only proves the key.',
        "That's why PushAs asks once if the email belongs to the same account. If it doesn't, your git host won't link the commits to you.",
        'You can use a key you have, also the one gh set up. A second account on the same git host needs its own. PushAs remembers where a key is and never copies it. Keys it creates have no passphrase, so keep the file to yourself.',
      ],
    },
    {
      id: 'sign',
      name: 'Signed commits',
      text: [
        'Git believes any name and email a commit has, so anyone can put yours on theirs. A signature is made with your key. Nobody else can make it, and your git host can show that the commit is really yours.',
        'The key you push with is not enough for that. It opens the door to a repo, like a pass, but says nothing about the commits you bring in. A signature is on each commit, like the one at the end of a letter.',
        'To sign, click an account, press Signature and turn it on. From then on git signs every new commit of that account with the SSH key it already has, from any terminal or editor. GitHub wants to have that key a second time, as a Signing Key, even when gh added it before: the same key, with Signing Key as the Key type. GitLab and Bitbucket use the one they have. On Codeberg and Gitea, press Verify next to it once.',
        'Do you have a GPG key? Choose GPG in that window. PushAs takes the key with the email of the account, and shows you where to add it on your host. If it has a passphrase, GnuPG asks for it in a window of its own.',
        'You can do without. Commits and pushes work the same, except in repos that only take signed commits. History shows whose key a commit was signed with, and warns when it belongs to another account. Commits you made before stay as they are.',
      ],
    },
    {
      id: 'lost',
      group: 'If something is off',
      name: 'When something moves',
      text: [
        'Rename or move a repo, a folder with an automatic account, or an SSH key, and PushAs finds it again by itself and tells you where. It looks around the old place and in your other folders.',
        "What it can't find is counted at the top. Click that to show PushAs the new place, or to let it go. A repo on a drive you took out only waits for the drive.",
        "If another key is in the place of the old one, PushAs asks you to check the connection again. If its own settings files are gone, it writes them again.",
      ],
    },
    {
      id: 'trouble',
      name: "When it won't work",
      text: [
        "PushAs works with the git on your computer. If there is none, it opens with a button to get it, and goes on by itself when it's there. If it doesn't notice, open PushAs again.",
        '`empty ident name` means the repo has no account, and you told git to stop such commits. Choose an account for it.',
        'An orange line under a repo tells what is in its way, such as settings of its own or a remote that uses https://. The button behind it solves that, and asks first when it takes something out.',
        "If the host doesn't know the key, copy the public key from the account card and add it there. When you come back, PushAs checks again by itself. A key with a passphrase has to be unlocked once with `ssh-add`.",
        'Some networks block SSH. On GitHub, GitLab and Bitbucket, PushAs then goes through port 443 by itself, with the same key. The round button on the account tries the usual port again. If a host still never answers, check your connection or VPN.',
        'For anything else there is Report a problem in Settings. It opens a page on GitHub with what you write and the error, without your names, emails, repos and folders. You see all of it first, and send it there yourself.',
      ],
    },
    {
      id: 'gh',
      name: 'GitHub CLI',
      text: [
        "Commands that start with gh, like opening a pull request, use the account signed in to gh. PushAs doesn't change that.",
        'Run `gh auth status` to see which one it is, and `gh auth switch` to change it.',
      ],
    },
    {
      id: 'keys',
      group: 'The app',
      name: 'Commands and keys',
      text: [
        'Press Ctrl or Cmd with K, and type what you want: a repo, a branch, a setting, or something to do, such as stash. The arrows choose, and Enter does it.',
        'In the window of a repo you find what goes with that repo first. English words work too when the app is in Thai.',
        'Ctrl or Cmd with / shows every shortcut. Press a key there, and it goes down on the screen.',
      ],
    },
    {
      id: 'shim',
      name: 'PushAs in the terminal',
      text: [
        'Turn on PushAs in the terminal in Settings. Then type `pushas .` in any folder, and its repo opens here. A repo that is new to PushAs goes into the list.',
        'The other way around works too: Terminal at the top of a repo opens yours in its folder.',
      ],
    },
    {
      id: 'look',
      name: 'Look and sound',
      text: [
        'The icons above the list show it as rows, as cards, or by owner. The button beside the filter sorts it by name, by where you committed last, or by tag. Or drag a repo to another place, and My order brings that back later. Appearance in Settings has the app icon, background, theme and language. Point at an icon or a background to try it.',
        'On a Mac, PushAs is in the menu bar too, also when the window is closed. A dot turns orange while a wrong commit can still be fixed. Turn it off in Appearance.',
        'Sound in Settings is a wheel. Push it to the side for the volume, all the way left is off. On the record player, press the record to play, turn it to wind, and press the key in the corner to give the app its color.',
      ],
    },
    {
      id: 'storage',
      name: 'Storage',
      text: [
        'See how much disk space each project takes, and how much of it is git history or can be installed and built again.',
        'It only reads sizes and never deletes anything.',
      ],
    },
    {
      id: 'move',
      name: 'Move to another computer',
      text: [
        'Accounts on another computer, in Settings, saves your accounts and their folders in one file. It has names, emails and hosts, but never your SSH keys.',
        'Open that file in PushAs on the other computer and choose which accounts to add. Each gets a new key there, which you then add to its host.',
      ],
    },
    {
      id: 'update',
      name: 'Updates',
      text: [
        'PushAs looks for a new version when it opens and every hour after that. Press Update, and it installs it, opens again and shows what changed. Later keeps it waiting at the top right.',
        "It only installs versions signed with PushAs's own key. Click the version at the top right to see what changed, or to check right away.",
      ],
    },
    {
      id: 'data',
      name: 'Your data',
      text: [
        'Everything stays on this computer. PushAs has no server and saves no passwords or tokens. It talks to your git host only for what you press, such as Fetch or Push. By itself, it asks GitHub which version is the latest, your host who locked a file in repos with Git LFS, and fetches if you turned that on.',
        "Before you uninstall it, set every repo to No account and remove your automatic folders. If the settings folder disappears first, git goes back to this computer's default without a warning.",
      ],
    },
  ],
  th: [
    {
      id: 'start',
      group: 'เริ่มใช้',
      name: 'เริ่มตรงนี้',
      text: [
        'เลือก account ให้ repo แค่ครั้งเดียว หลังจากนั้นทุก commit และ push ใน repo นั้นก็ใช้ account นี้เอง',
        'เพิ่ม account เชื่อมต่อ key เพิ่ม folder ที่เก็บโค้ด แล้วเลือก account ให้แต่ละ repo เท่านี้ก็ไม่ต้องสลับอะไรอีกเลย การ์ด account ลากสลับลำดับได้ หรือกด Alt ค้างแล้วกดลูกศร',
        'Account ถูกบันทึกไว้ในตัว repo เอง ถึงปิด PushAs อยู่ก็ยังทำงาน ส่วน remote ที่ขึ้นต้นด้วย https:// จะวิ่งผ่าน SSH แทน',
        'Repo ที่ยังไม่มี account จะใช้อีเมลกลางของเครื่อง ดูได้ในรายการว่าเป็นอีเมลไหน ปุ่ม “ตั้งทั้ง … ตัวเป็น” เหนือรายการ ตั้ง account เดียวกันให้ทุกตัวที่ยังไม่มีในครั้งเดียว โดยจะถามก่อน',
      ],
    },
    {
      id: 'begin',
      name: 'เริ่มโปรเจกต์ใหม่',
      text: [
        'กด “เพิ่ม repo” เลือก “Folder ในเครื่องนี้” แล้วเลือกโปรเจกต์ที่ยังไม่มี git เลือก account แล้วกด “Init git” ส่วน commit แรกจะเปิดให้ทำเลย หรือให้ทำตอน push ครั้งแรกก็ได้',
        'ไฟล์ที่ชื่อเหมือนรหัสผ่านหรือ key เช่น `.env` จะไม่ถูกเอาเข้า git ของที่ติดตั้งหรือ build ใหม่ได้ เช่น `node_modules` ก็เหมือนกัน หน้าต่างจะบอกก่อนว่ามีอะไรบ้าง แต่ PushAs ไม่ได้หารหัสผ่านที่เขียนอยู่ในไฟล์อื่น',
        'ถ้าจะ publish ให้เลือก account แล้วสร้าง repo เปล่าใน host ของ account นั้น จากนั้นกด Push repo จะขึ้นไปที่ host ของ account จะเป็น GitHub, GitLab, Bitbucket, server ของคุณเอง หรือที่อื่นก็ได้ ถ้าเป็น GitHub ฟอร์มจะกรอกไว้ให้แล้ว และตั้งเป็น private ส่วน repo ที่ยังไม่มี remote จะมีปุ่มนี้ให้ในรายการ',
      ],
    },
    {
      id: 'clone',
      name: 'เพิ่มหรือ clone repo',
      text: [
        'กด “เพิ่ม repo” ถ้ามีอยู่ในเครื่องแล้วให้เลือก folder กดเปิด folder ข้างในเพื่อเลือก repo ทีละตัว หรือกดปุ่มกลมเพื่อเอาทั้งหมด แต่ละ repo มีโลโก้และชื่อ host บอกไว้ ถ้ายังไม่มี host ก็บอกเหมือนกัน จะลาก folder มาวางบนหน้าต่างเลยก็ได้',
        'ถ้ายังไม่มีในเครื่อง ให้เลือก “Clone repo” วางลิงก์จาก git host ไหนก็ได้ หรือวาง `git clone` มาทั้งบรรทัดก็ได้ แล้วดูว่า account กับที่เก็บถูกไหม จากนั้น commit และ push ในนั้นจะใช้ account นี้',
        'ถ้ามี folder ชื่อนั้นอยู่แล้ว PushAs จะให้ต่อกับ folder นั้นแทน',
      ],
    },
    {
      id: 'part',
      name: 'เอา repo ใหญ่มาแค่บางส่วน',
      text: [
        'บาง repo ใหญ่จน clone นาน ตรง “เอามาแค่ไหน” ให้เลือก “ไม่เอาไฟล์เก่า” จะได้ commit ครบ ส่วนไฟล์เก่า git จะโหลดให้ตอนที่คุณเปิดดู หรือเลือก “แค่ล่าสุด” ซึ่งเร็วที่สุด ได้ branch ละหนึ่ง commit แล้วค่อยกด “โหลดที่เหลือ” ท้าย History ทีหลัง',
        'ถ้า repo เดียวมีหลายโปรเจกต์ เก็บไว้เฉพาะ folder ที่ทำอยู่ก็ได้ กด “อื่นๆ” ด้านบนของ repo แล้วกด “เลือก folder ที่จะเก็บในเครื่อง”',
        'Folder ที่เหลือยังอยู่ใน git และบน host ครบ ส่วนไฟล์ที่คุณแก้ค้างไว้ หรือที่ git ไม่ได้เก็บ เช่น `.env` จะยังอยู่ในเครื่องนี้',
      ],
    },
    {
      id: 'join',
      name: 'ต่อ folder กับ remote',
      text: [
        'ใช้ตอนที่มีไฟล์อยู่ในเครื่อง และ repo บน host ก็มีไฟล์อยู่แล้ว เพิ่ม folder นั้น หรือกดปุ่ม publish ที่แถวของมัน เลือก “มีบน GitHub แล้ว” แล้ววางลิงก์',
        'ไฟล์ที่คุณยังไม่มีจะเข้ามา ไฟล์ไหนมีทั้งสองฝั่งจะใช้ของคุณ ส่วนของอีกฝั่งยังอยู่ในประวัติ',
        'ยังไม่มีอะไรขึ้นไปจนกว่าจะกด Push ถ้าคุณกับคนอื่นแก้บรรทัดเดียวกัน ไฟล์ของคุณจะอยู่เหมือนเดิม กด “แก้ที่นี่” แล้วเลือกได้ว่าจะเก็บอันไหน',
      ],
    },
    {
      id: 'hosts',
      name: 'Git host ที่ใช้ได้',
      text: [
        'ตอนเพิ่ม account มีให้เลือกทั้ง GitHub, GitLab, Bitbucket, Codeberg, Gitea, Azure DevOps, AWS CodeCommit, Hugging Face และอื่นๆ ถ้าเป็น server ของตัวเอง ให้เลือก “Host อื่น” แล้วพิมพ์ชื่อ มี port ก็ใส่ต่อท้ายได้ เช่น `git.example.com:7999`',
        'บาง host ต้องรู้มากกว่านั้น Launchpad กับ SourceForge ใช้ชื่อของคุณบนเว็บนั้น ส่วน AWS ใช้ ID ที่ออกให้ตอนเพิ่ม key ในฟอร์มจะมีช่องให้ใส่ และ Azure DevOps กับ AWS รับเฉพาะ key แบบ RSA PushAs เลยสร้างแบบนั้นให้',
        'Azure DevOps ปล่อย key ทุกตัวผ่าน แล้วค่อยดูจริงตอนเปิด repo เลยต้อง clone หรือ fetch สักตัวก่อน ถึงจะรู้ว่า key ของคุณใช้ได้',
        'ทุกอย่างวิ่งผ่าน SSH ส่วน pull request กับการสร้าง repo จะเปิดในเว็บของ host PushAs จึงไม่ต้องใช้รหัสผ่านหรือ token เลย',
      ],
    },
    {
      id: 'auto',
      name: 'Account อัตโนมัติ',
      text: [
        'ตั้ง account ให้ทั้ง folder ได้ ทุก repo ในนั้นจะใช้ account นั้น ตัวที่ clone มาทีหลังก็ใช้ได้ทันที และขึ้นในรายการเอง',
        'Repo ที่ตั้ง account เองไว้แล้วยังใช้ตัวเดิม ถ้าอยากให้กลับไปตาม folder ให้เลือก “ตาม folder” ที่ป้ายของมัน',
        'ในหน้าเดียวกัน เปิดห้าม commit ใน repo ที่ยังไม่มี account ได้ด้วย พอไปเจอ git จะบอกว่า `empty ident name`',
        'Repo ใหม่ที่อยู่ที่อื่น ให้กด “เพิ่ม repo” แล้วเลือก folder เดิมอีกครั้ง PushAs หาลึกลงไป 4 ชั้น',
      ],
    },
    {
      id: 'agents',
      name: 'AI agent และ editor',
      text: [
        'ไม่ต้องตั้งค่าอะไรเพิ่ม โปรแกรมไหนที่สั่ง git ก็ได้ account ของ repo ที่มันอยู่ไปเอง',
        'ยกเว้นโปรแกรมที่ตั้งตัวตนเองด้วย `git -c user.email=…` หรือ `GIT_SSH_COMMAND` แบบนี้จะทับค่าของ PushAs เลยควรสั่ง agent ไว้ว่าอย่าทำ อยากรู้ว่าจะ commit เป็นใคร ให้รัน `git config user.email`',
      ],
    },
    {
      id: 'submodules',
      name: 'Submodule และ monorepo',
      text: [
        'Submodule มี account ของตัวเอง ถ้าตัวไหนยังไม่อยู่ในรายการ PushAs จะเตือนไว้ใต้ repo แม่ กดครั้งเดียวก็เพิ่มได้ ในหน้าต่างของ repo แม่ submodule อยู่ทางซ้าย พร้อมปุ่มพาไปที่ commit ที่ repo ต้องการ',
        'Worktree ใช้ account ตาม repo ของมัน ส่วน monorepo ที่มี .git อันเดียวจะใช้ account เดียวทั้งก้อน',
      ],
    },
    {
      id: 'tags',
      name: 'ติด tag ให้ repo',
      text: [
        'Tag ช่วยจัด repo เป็นกลุ่ม เช่น ลูกค้า ทีม หรืองานที่ไว้ทำทีหลัง หน้าตาเป็นปุ่มมีไฟอยู่เหนือรายการ กดอันไหนก็เห็นเฉพาะ repo ของอันนั้น กดอีกครั้งก็กลับมาครบ',
        'ลาก tag ลงมาวางบน repo เพื่อติด ถ้าจะเอาออก ลากมันออกจาก repo แล้วปล่อย ไฟจะดับแล้วหายไป ถ้าปล่อยบน repo อื่นก็ย้ายไปอยู่ที่นั่น กด Escape คือไม่เอาแล้ว',
        'ถ้าจะดู tag ทั้งหมดของ repo เดียว กดรูป tag เล็กๆ ข้างชื่อเจ้าของ หรือคลิกขวาแล้วเลือก Tag อันที่ติดอยู่จะมีไฟบนจอ กดอันข้างล่างแล้วมันจะบินขึ้นไปติด หรือพิมพ์ชื่อใหม่ก็ได้',
        'ปุ่มบวกเหนือรายการเปิดหน้าต่างที่มี tag ทั้งหมด พิมพ์ชื่อ เลือกสีกับความเข้ม แล้วกดเพิ่ม มันจะบินลงไปเข้าที่ ถ้ากดอันไหนก็เปลี่ยนชื่อ สี ความเข้ม เลือก repo หรือเอาออกได้ คลิกขวาที่ tag ก็ไปที่เดียวกัน',
        'ลาก tag เรียงลำดับเองได้ ทั้งในทุกหน้าต่างและเหนือรายการ ถ้ามีเยอะ ที่เหลือจะอยู่ในลิ้นชัก กดตัวเลขข้างๆ เพื่อเปิด ในแถวของ repo จะเห็นสามอันแรก ช่องค้นหา repo กับ Ctrl หรือ Cmd กับ K ก็หา tag ได้',
        'Tag อยู่ใน PushAs ในเครื่องนี้เท่านั้น git กับ host ไม่รู้เรื่องด้วย ย้าย folder ของ repo หรือเอาออกจากรายการแล้วเพิ่มกลับมา tag ก็ยังอยู่',
      ],
    },
    {
      id: 'remove',
      name: 'เอา repo ออก',
      text: [
        'กดกากบาทที่แถวของมัน แล้วเลือกว่าจะเอาออกแค่ไหน: แค่แถวในรายการ เอา git ออกด้วย หรือลบทั้ง folder',
        'ถ้าเอาออกแค่จากรายการ repo จะเลิกใช้ account นั้น และไม่มีอะไรของ PushAs ค้างอยู่ข้างใน ถ้าอยู่ใน folder ที่ตั้ง account อัตโนมัติไว้ จะใช้ account ของ folder นั้นต่อ พอเพิ่มกลับมา ก็ได้ account เดิมคืน',
        'สองอย่างหลังจะถามอีกครั้ง และนับให้ก่อนว่ามี commit ที่ยังไม่ได้ push กับไฟล์ที่ยังไม่ได้ commit เท่าไร ทุกอย่างย้ายไปถังขยะของเครื่อง เปลี่ยนใจแล้วหยิบกลับมาได้',
        'git ที่อยู่ในถังขยะจะชื่อ `shop.git` วางกลับใน folder แล้วตั้งชื่อว่า `.git` ก็ใช้ต่อได้',
      ],
    },
    {
      id: 'tour',
      group: 'ใน repo',
      name: 'รู้จักหน้า repo',
      text: [
        'กดที่ repo แล้วจะเปิดเป็นแท็บ ปุ่ม Repo มุมซ้ายบนพากลับไปที่รายการ ตัวที่เปิดไว้จะอยู่เหมือนตอนที่คุณออกมา ลากแท็บเพื่อสลับที่ได้ หรือกด Alt ค้างแล้วกดลูกศร กด Ctrl หรือ Cmd กับ W เพื่อปิดแท็บ และ Ctrl กับ Tab เพื่อไปแท็บถัดไป',
        'ทางซ้ายคือทุกอย่างที่มีชื่อ ทั้ง branch, remote, tag, stash และ worktree กดหนึ่งครั้งเพื่อดูใน History ดับเบิลคลิกที่ branch เพื่อ switch ไป และคลิกขวาเพื่อดูว่าทำอะไรกับมันได้บ้าง',
        'ใน History รายการ commit อยู่ข้างบน อันที่เลือกอยู่ข้างล่าง พร้อมไฟล์และบรรทัดที่แก้ ลากเส้นตรงกลางเพื่อให้ฝั่งไหนกว้างขึ้นก็ได้ ดับเบิลคลิกที่เส้นแล้วสองฝั่งจะเท่ากันเหมือนเดิม',
      ],
    },
    {
      id: 'changes',
      name: 'แก้ไฟล์แล้ว commit',
      text: [
        'กดที่ repo แท็บ Changes จะบอกทุกไฟล์ที่ต่างไปจาก commit ล่าสุด และตามไปเรื่อยๆ ระหว่างที่คุณแก้ใน editor กดที่ไฟล์เพื่อดูว่าแก้อะไรไป',
        'ปุ่ม < > เปิด repo หรือไฟล์ใน editor ของคุณ ถ้ามีหลายตัว PushAs จะถามครั้งเดียวว่าใช้ตัวไหน เปลี่ยนทีหลังได้ใน ตั้งค่า > Editor จะเลือกแอปไหนก็ได้',
        'กดบวกเพื่อ stage ทั้งไฟล์ หรือ stage แค่บางส่วนก็ได้ ถ้ายังไม่ได้ stage อะไร ปุ่ม commit จะเอาไปทั้งหมด ส่วน account กับอีเมลที่ commit นี้จะใช้ อยู่เหนือช่องข้อความ',
        'กด “ทิ้งที่แก้” แล้วไฟล์แบบที่เป็นอยู่ตอนนี้จะไปอยู่ในถังขยะของเครื่อง หยิบกลับมาได้ ส่วน “แก้ commit ล่าสุด” ถ้า push ไปแล้วจะถามก่อน เพราะแก้แล้วต้อง force push',
        'ถ้า repo มีตัวตรวจแล้วมันไม่ให้ commit ในข้อความจะบอกว่าเพราะอะไร กด “Commit โดยไม่ผ่านตัวตรวจ” เพื่อข้ามไปได้ เฉพาะครั้งนั้นครั้งเดียว ข้อความที่พิมพ์ค้างไว้ไม่หายด้วย ถึงจะปิดแอปไปก่อน commit',
        'ใช้คีย์บอร์ดก็ได้ ลูกศรเลื่อนไปทีละไฟล์ space bar คือ stage และ Ctrl หรือ Cmd กับ Enter คือ commit',
      ],
    },
    {
      id: 'pieces',
      name: 'ทีละบรรทัด หรือหลายไฟล์',
      text: [
        'กดที่เลขบรรทัดที่แก้ หรือลากคลุมหลายบรรทัด แล้วปุ่มบวกจะ stage เฉพาะบรรทัดนั้น ส่วนปุ่มลูกศรจะทิ้งเฉพาะบรรทัดนั้น',
        'กด Ctrl หรือ Cmd ค้างแล้วคลิกเพื่อเลือกหลายไฟล์ ถ้ากด Shift จะได้ทั้งช่วง จากนั้นจะมีถาดเล็กๆ ขึ้นมาให้ stage, ทิ้ง หรือ stash เฉพาะที่เลือก และคลิกขวาเพื่อใส่ไฟล์, folder หรือไฟล์นามสกุลนั้นใน `.gitignore` ได้ด้วย',
        'จุดสามจุดเหนือไฟล์ใช้เปลี่ยนเป็นแบบซ้ายขวา หรือซ่อนที่ต่างแค่ช่องว่าง',
        'ถ้ามีคนเขียนด้วยกัน กดปุ่มรูปคนข้างปุ่ม Commit เพื่อใส่ชื่อเขา แล้ว git host จะแสดงทั้งสองคน ถ้า repo มี commit template ข้อความก็จะเริ่มจากอันนั้น',
      ],
    },
    {
      id: 'ignore',
      name: 'อะไรไม่เข้า git บ้าง',
      text: [
        'รหัสผ่านกับของที่ build ใหม่ได้ไม่ควรอยู่ใน git กดอื่นๆ ด้านบนของ repo แล้วเลือก “อะไรไม่เข้า git บ้าง” กดอันที่ไม่อยากให้เข้า แล้วไฟของมันจะติด',
        'ข้างล่างคือบรรทัดของ `.gitignore` กดไฟแล้วบรรทัดจะเขียนให้เอง หรือจะเขียนเองก็ได้ เช่น `*.log` คือทุกไฟล์ที่ลงท้ายแบบนั้น ไฟจะบอกทันทีว่า git เข้าใจว่าอย่างไร และจะยังไม่บันทึกจนกว่าจะกดบันทึก',
        'ถ้า git มีไฟล์นั้นอยู่แล้ว เขียนบรรทัดไว้อย่างเดียวจะไม่มีผล หน้าต่างจะบอก และเอาออกจาก git ให้ได้ด้วย ไฟล์ยังอยู่ในเครื่องนี้ แต่ของคนอื่นจะหายตอน pull ถ้าเปลี่ยนใจ กดเลิกทำแล้วกลับมาครบ',
      ],
    },
    {
      id: 'push',
      name: 'Fetch, pull และ push',
      text: [
        'Fetch คือถาม host ว่ามีอะไรใหม่ โดยยังไม่แตะไฟล์ของคุณ branch ที่มีคนลบบน host แล้วก็จะหายจากรายการด้วย ปุ่มลูกศรวนเหนือรายการจะถามให้ทุก repo พร้อมกัน ลูกศรเล็กข้างปุ่มตั้งให้ PushAs ถามเองทุกไม่กี่นาทีได้ ส่วนเลขบนปุ่ม Pull หรือ Push บอกว่ามีกี่ commit รออยู่ และแต่ละ repo ใช้ account ของตัวเอง',
        'ถ้ามี commit ผิด account จะให้แก้ก่อนแล้วค่อย push เพราะ push ไปแล้วจะแก้ไม่ได้ push ธรรมดาไม่ทับอะไรบน host มีแค่ force push ที่ทับได้ และจะให้ดูก่อนว่าอะไรจะหาย',
        'ตอน pull ไฟล์ของคุณก็ไม่โดนทับ รวมถึงไฟล์ที่ git ไม่ได้เก็บ เช่น `.env` ถ้าชื่อชนกัน PushAs จะหยุดก่อน แล้วบอกว่าต้องเปลี่ยนชื่อไฟล์ไหน ถ้าแก้บรรทัดเดียวกันทั้งสองฝั่ง ให้กด “แก้ที่นี่” ส่วนลูกศรเล็กข้างปุ่ม Pull ใช้เลือกว่าจะ merge หรือ rebase',
        'ถ้า host ไม่ยอมรับ ในข้อความจะมีปุ่มให้ไปต่อ เช่น เปลี่ยนไปใช้ account อื่นของคุณที่ push ได้ และถ้า branch ตามอันที่ชื่อไม่เหมือนกันบน host จะให้เลือกว่า push ไปอันไหน',
      ],
    },
    {
      id: 'force',
      name: 'Force push',
      text: [
        'พอจัดหรือ rebase commit ที่ push ไปแล้ว บน host จะยังเป็นของเก่า push ธรรมดาเลยไม่ผ่าน PushAs จะเปิดให้ดูว่าถ้า force push แล้วจะเกิดอะไรขึ้น',
        'จะเห็นทุก commit ที่จะหายไปจาก host อันที่มีแค่ที่นั่นอยู่บนสุด ถ้ายังไม่เปิดสวิตช์ว่ารู้แล้ว ก็ยังไม่มีอะไรเกิดขึ้น จะเปลี่ยนไปกด Pull แทนในหน้าต่างเดียวกันก็ได้',
        'Force push จะทับเฉพาะของที่คุณเห็นแล้ว ถ้าระหว่างนั้นมีคน push เพิ่ม มันจะหยุดแล้วแสดงรายการใหม่ ทำไปแล้วเปลี่ยนใจ กด “เอากลับมา” ในข้อความ commit เดิมก็กลับไปอยู่บน host',
      ],
    },
    {
      id: 'branch',
      name: 'Branch และ tag',
      text: [
        'Branch, remote และ tag ของ repo อยู่ทางซ้ายของหน้าต่าง ถ้าหน้าต่างแคบ ให้กดที่ชื่อ branch ด้านบน ดับเบิลคลิกที่ branch เพื่อ switch ไป',
        'กดจุดสามจุดข้างชื่อ หรือคลิกขวา จะเห็นว่าทำอะไรได้บ้าง เช่น merge, rebase, เปลี่ยนชื่อ, ลบ, push tag หรือเปิด pull request บน host',
        'ตอน switch ที่แก้ไว้จะตามไปด้วย ถ้าตามไปไม่ได้ PushAs จะให้ stash ไว้ก่อน',
        'ถ้า rebase แล้วต้องแก้ commit ที่อยู่บน host จะถามก่อน ส่วนตอนลบ branch จะบอกก่อนว่ามีกี่ commit ที่อยู่แค่ในนั้น ลบผิดก็กด “เอากลับมา” ในข้อความได้ ถ้ามี branch ค้างเยอะ “ล้าง branch ที่จบแล้ว” จะหาอันที่ merge แล้วหรือหายจาก host ไปแล้ว มาให้ลบทีเดียว',
      ],
    },
    {
      id: 'merge',
      name: 'Merge ได้สามแบบ',
      text: [
        'กด “Merge เข้า” branch ที่อยู่ จากเมนูของ branch อื่น จะเห็นก่อนว่ารวมแล้วสองเส้นจะเป็นยังไง ถ้าเอาแบบปกติก็กด Enter ได้เลย',
        'Fast-forward แค่เลื่อน branch ของคุณไปข้างหน้า ใช้ได้ตอนที่ branch คุณไม่มี commit ของตัวเอง ส่วน merge commit จะเพิ่มอีกหนึ่งอันไว้ข้างบน ย้อนมาดูทีหลังก็ยังรู้ว่าตรงนี้เคยเป็น branch และ squash จะรวมทุกอย่างเป็น commit ใหม่อันเดียว มีข้อความเขียนไว้ให้แล้ว พร้อมชื่อทุกคนที่ช่วยเขียน',
        'PushAs จำไว้ว่าแต่ละ repo ใช้แบบไหน และกด “เอากลับมา” ในข้อความเพื่อย้อนได้',
      ],
    },
    {
      id: 'stash',
      name: 'Stash',
      text: [
        'Stash คือเก็บทุกอย่างที่แก้ไว้ก่อน รวมไฟล์ใหม่ด้วย แล้วไฟล์จะกลับไปเหมือน commit ล่าสุด กด Stash ด้านบน จะตั้งชื่อไว้ด้วยก็ได้',
        'กดที่ stash ทางซ้ายเพื่อดูว่าข้างในมีอะไร Pop คือเอากลับมาแล้วลบออกจากรายการ ส่วน Apply คือเอากลับมาแต่ยังเก็บไว้',
        'ถ้า drop ผิดตัว กด “เอากลับมา” ในข้อความได้',
      ],
    },
    {
      id: 'clash',
      name: 'Conflict',
      text: [
        'ถ้าทั้งสองฝั่งแก้บรรทัดเดียวกัน git จะเลือกแทนคุณไม่ได้ เจอได้ทั้งตอน merge, rebase, cherry-pick, revert, pull และ stash PushAs จะวางสองฝั่งไว้ติดกัน พร้อมชื่อ branch ที่มา',
        'เลือกทีละจุดว่าจะเอา Ours, Theirs, ทั้งสอง หรือไม่เอาเลย หรือกด “เขียนเอง” แล้วพิมพ์ตรงนั้นได้เลย จะไปแก้ใน editor ก็ได้ แล้วกลับมากด “แก้เสร็จแล้ว” สลับไปดูไฟล์อื่นก่อนก็ได้ ที่เลือกไว้ยังอยู่',
        'ถ้าจะเอาฝั่งเดียวทั้งไฟล์ กด “ใช้ ours ทั้งไฟล์” หรือ “ใช้ theirs ทั้งไฟล์” ถ้าคุณแก้ไฟล์นั้นเองไว้ ของเดิมจะลงถังขยะของเครื่องก่อน',
        'พอครบทุกไฟล์ก็กด “ทำต่อ” ถ้าเปลี่ยนใจ กด Abort แล้วทุกอย่างจะกลับไปเหมือนก่อนเริ่ม',
      ],
    },
    {
      id: 'graph',
      name: 'History',
      text: [
        'กดที่แถบจุดของ repo ในรายการ หรือกด History ในหน้าต่างของมัน ในหน้านี้สีคือ branch แต่สีส้มยังแปลว่าผิด account เหมือนเดิม ส่วนวงแหวนคือ commit ของคนอื่น ถ้าป้ายชื่อ branch มีโลโก้ของ host ต่อท้าย แปลว่าบน host ก็อยู่ที่ commit เดียวกัน',
        'กดที่ commit เพื่อดูคำอธิบายกับไฟล์ กดที่ไฟล์เพื่อดูว่าแก้อะไรไป ที่เหลืออยู่ในคลิกขวา ทั้ง switch ไปที่ commit นั้น, แตก branch หรือติด tag ตรงนั้น, cherry-pick, revert และ reset',
        'กด Ctrl หรือ Cmd ค้างแล้วคลิกเพื่อเลือกหลาย commit จากนั้นเทียบสองอันกัน หรือ cherry-pick ทั้งหมดทีเดียวก็ได้ ถ้าจะเทียบ branch กับอันที่อยู่ตอนนี้ ให้กดจุดสามจุดข้างชื่อ branch',
        'ค้นได้ทั้งข้อความ ชื่อคน branch ID ของ commit วันที่แบบ `2026-12-25` และไฟล์แบบ `App.svelte` หรือ `src/` โดยดูจาก commit ที่อ่านมาแล้ว ทีละ 3,000 อัน กด “หาใน commit ที่เก่ากว่า” เพื่อย้อนหาต่อ',
      ],
    },
    {
      id: 'tidy',
      name: 'จัด commit',
      text: [
        'กด “จัด commit” ใน History แล้วแต่ละ commit จะเป็นการ์ดหนึ่งใบ ลากเพื่อสลับที่ รวมเข้ากับอันข้างล่าง แก้ข้อความ หรือตัดออกก็ได้',
        'ตราบใดที่ยังไม่กด “จัดเลย” commit จริงจะยังเหมือนเดิม กดไปแล้วก็ยังย้อนได้ด้วย “เอากลับมา” ในข้อความ',
        'Commit ที่อยู่บน host แล้วจะล็อกไว้ ปลดล็อกได้ แต่หลังจากนั้นต้อง force push และทุกคนที่ดึงไปแล้วต้องมาเอาของคุณใหม่',
      ],
    },
    {
      id: 'into',
      name: 'ใส่เพิ่มใน commit เก่า',
      text: [
        'ถ้าลืมอะไรที่ควรอยู่ใน commit ก่อนหน้า ให้ stage ไว้ แล้วกดลูกศรเล็กข้าง “แก้ commit ล่าสุด” จากนั้นเลือก commit อันที่แก้ไฟล์เดียวกันจะอยู่บนสุด ถ้ายังไม่ได้ stage อะไร ของที่แก้ไว้จะเข้าไปทั้งหมด',
        'มีแค่ commit นั้นที่เปลี่ยน อันที่อยู่หลังมันยังทำเหมือนเดิม แค่ได้ ID ใหม่ ใน History ก็สั่งได้จากเมนูของ commit',
        'ถ้าใส่แล้วไม่ลงตัว ก็เลือกได้ว่าจะเก็บอันไหน เหมือน conflict ทั่วไป กด “เอากลับมา” ในข้อความแล้วทุกอย่างจะเหมือนเดิม ส่วน commit ที่อยู่บน host แล้วจะถามก่อน',
      ],
    },
    {
      id: 'reset',
      name: 'Reset แบบ soft, mixed, hard',
      text: [
        'ใน History คลิกขวาที่ commit ที่อยากกลับไป แล้วเลือก “Reset มาที่นี่” commit หลังจากนั้นจะหลุดจาก branch ส่วนที่แก้ไว้ในนั้นจะเอายังไง เลือกได้สามแบบ',
        'Soft เก็บที่แก้ไว้แบบ stage แล้ว พร้อมรวมเป็น commit ใหม่ Mixed เก็บไว้ในไฟล์ แต่ยังไม่ stage ส่วน Hard ทำให้ไฟล์กลับไปเป็นเหมือนตอนนั้น ถ้ามีที่แก้ค้างไว้หลัง commit ล่าสุด จะไปอยู่ในถังขยะของเครื่อง',
        'กด “เอากลับมา” ในข้อความ แล้วทุกอย่างจะกลับมาครบ ส่วน commit ที่อยู่บน host แล้วจะยังอยู่บนนั้นจนกว่าจะ force push ถ้าคนอื่นดึงไปแล้ว ใช้ Revert จะปลอดภัยกว่า เพราะเป็นการเพิ่ม commit ใหม่ที่แก้กลับ',
      ],
    },
    {
      id: 'files',
      name: 'ไฟล์ทั้งหมดของ commit',
      text: [
        'ดูทั้งโปรเจกต์แบบที่เป็นตอน commit นั้นได้ โดยไม่ต้อง switch ไป เลือก “ดูไฟล์ทั้งหมด ณ ตรงนี้” จากเมนูของ commit, branch หรือ tag',
        'กดเปิด folder ไปเรื่อยๆ หรือพิมพ์ชื่อบางส่วนเพื่อหา แล้วอ่านไฟล์, copy, ดูว่าใครเขียนแต่ละบรรทัด หรือเอาเวอร์ชันนั้นกลับมาก็ได้',
        'ถ้าอยากดูไฟล์ของ commit ที่อยู่ตอนนี้ กด “อื่นๆ” ด้านบนของ repo แล้วเลือก “ไฟล์ทั้งหมด”',
      ],
    },
    {
      id: 'blame',
      name: 'ย้อนดูในโค้ด',
      text: [
        'เลือก “ใครเขียนแต่ละบรรทัด” จากจุดสามจุดเหนือไฟล์ จะเห็นชื่อคนกับ commit อยู่ข้างโค้ด จากตรงนั้นเปิดดูไฟล์ก่อนแก้ครั้งนั้นได้ ย้อนลงไปเรื่อยๆ ก็ได้',
        'ปุ่ม < > ในช่องค้นหาของ History ใช้หาในตัวโค้ด พิมพ์คำที่ต้องการ แล้วจะเจอว่า commit ไหนเอาเข้ามา commit ไหนเอาออก ส่วนประวัติของไฟล์เดียวจะตามต่อให้ถึงไฟล์จะเคยชื่ออื่น',
        'ถ้าอยากได้เวอร์ชันเก่า กด “เอาเวอร์ชันนี้กลับมา” จะเปลี่ยนแค่ไฟล์นั้น ของที่มีอยู่จะไปอยู่ในถังขยะของเครื่องก่อน',
      ],
    },
    {
      id: 'hunt',
      name: 'หาตัวที่ทำพัง',
      text: [
        'อาทิตย์ก่อนยังใช้ได้ ตอนนี้พังแล้ว ให้เปิด History คลิกขวาที่ commit ที่ยังใช้ได้ แล้วเลือก “Bisect: หาตัวที่ทำพังหลังจากนี้”',
        'PushAs จะพาไฟล์ไปอยู่ที่ commit ตรงกลาง ลองดูแล้วกด “ใช้ได้” หรือ “พัง” ตอบแต่ละครั้งจะเหลือให้หาอีกครึ่งเดียว มี 100 commit ก็ลองแค่ราว 7 ครั้ง',
        'สุดท้ายจะเห็นว่า commit ไหนทำพัง กด “กลับที่เดิม” แล้วจะกลับไปตรงที่คุณเคยอยู่',
      ],
    },
    {
      id: 'places',
      name: 'เอา commit ที่หายกลับมา',
      text: [
        'Commit ที่หายไปเพราะ reset หรือลบ branch ยังอยู่ในเครื่องอีกหลายสัปดาห์ กด “อื่นๆ” ด้านบนของ repo แล้วเลือก “ที่ที่เคยอยู่”',
        'จะเห็นทุกจุดที่ repo นี้เคยไปอยู่ กด “หลุดไป” เพื่อดูเฉพาะ commit ที่ไม่มี branch ไหนเก็บไว้แล้ว',
        'กด “Branch ใหม่ตรงนี้” ก็ได้ commit นั้นคืนมา โดยอย่างอื่นไม่เปลี่ยน จะย้าย branch ที่อยู่ตอนนี้กลับไปจุดนั้นเลยก็ได้',
      ],
    },
    {
      id: 'trees',
      name: 'ทำงานสอง branch พร้อมกัน',
      text: [
        'Worktree คือ folder อีกอันของ repo เดิม แต่อยู่คนละ branch ไปแก้งานด่วนในนั้นได้ โดยงานที่ค้างอยู่ตรงนี้ไม่ต้องขยับ',
        'กดบวกข้าง Worktree ทางซ้าย folder ใหม่จะอยู่ข้าง folder ของ repo และใช้ account เดียวกัน ส่วนไฟล์ที่ git ไม่ได้เก็บ เช่น `.env` จะไม่ตามไปด้วย',
        'ใช้เสร็จแล้ว กด “เอา folder ออก” ในเมนูของมัน folder จะไปอยู่ในถังขยะของเครื่อง แต่ branch ยังอยู่',
      ],
    },
    {
      id: 'patch',
      name: 'Patch',
      text: [
        'Patch คือไฟล์ที่เก็บว่าแก้อะไรไป ใช้ส่งทางเมลหรือแชทเวลาที่ push ไม่ได้ บันทึก commit เป็น patch ได้จากเมนูใน History ส่วนของที่เพิ่งแก้อยู่ใน “อื่นๆ” ด้านบน',
        '“รับ patch” ก็อยู่ใน “อื่นๆ” เหมือนกัน commit ที่เข้ามาจะยังเป็นชื่อคนที่เขียน ถ้าใส่แล้วไม่ลงตัว ก็เลือกได้ว่าจะเก็บอันไหน เหมือน conflict ทั่วไป',
      ],
    },
    {
      id: 'big',
      name: 'ไฟล์ใหญ่และการล็อก',
      text: [
        'Git เก็บไฟล์ไว้ทุกเวอร์ชัน พวกวิดีโอหรือไฟล์งานออกแบบเลยทำให้ repo ช้า Git LFS จะเก็บไฟล์พวกนี้แยกไว้ข้างนอก คลิกขวาที่ไฟล์ใน Changes แล้วเลือก “เก็บใน Git LFS” จะมีผลกับทุกไฟล์นามสกุลเดียวกันตั้งแต่ commit หน้า ส่วน commit เก่าจะเหมือนเดิม',
        'รูปสองเวอร์ชัน merge กันไม่ได้ ถ้ากำลังทำไฟล์ไหนอยู่ก็ล็อกไว้ก่อน กดรูปแม่กุญแจในหน้าไฟล์ทั้งหมด หรือคลิกขวาใน Changes ทุกคนที่ใช้ Git LFS จะเห็นว่าคุณทำอยู่ และดูได้ใน “ไฟล์ที่ล็อกไว้” ทางซ้ายว่าใครล็อกอะไรไว้บ้าง',
        'ตอนดูว่าแก้อะไรไป ไฟล์ใน Git LFS จะมีป้ายบอกและเห็นขนาดจริง ถ้าเครื่องนี้ยังไม่มี Git LFS จะมีปุ่มให้ไปโหลด',
      ],
    },
    {
      id: 'orange',
      group: 'Account ที่ถูก',
      name: 'จุดและสี',
      text: [
        'หนึ่งจุดคือหนึ่ง commit หนึ่งแถวตั้งคือหนึ่งวัน สีคือ account ที่ใช้ ส่วนสีส้มแปลว่าควรเข้าไปดู เช่น ผิด account ยังไม่มี account หรืออีเมลยังไม่ได้ยืนยัน',
        'commit ใหม่หล่นลงกราฟเอง กดที่วันเพื่อดู commit ของวันนั้น หรือกดชื่อใต้กราฟเพื่อดูเฉพาะ account นั้น ลูกศรใช้ย้อนเวลา กดช่วงวันที่ตรงกลางเพื่อกลับมาวันนี้',
        'วันไหน commit เยอะมาก หนึ่งจุดจะแทนหลาย commit แบบทั้งปีใช้สีของ account ที่ commit เยอะสุดในวันนั้น จุดส้มที่มุมแปลว่ามีบางอันผิด ส่วน commit ของคนอื่นไม่ถูกนับ',
      ],
    },
    {
      id: 'fix',
      name: 'แก้ commit ที่ผิด account',
      text: [
        'กดปุ่มแก้ใน History ของ repo นั้น commit ที่ยังไม่ได้ push จะได้ชื่อกับอีเมลที่ถูก ส่วนอันที่ push ไปแล้วจะไม่แก้ เพราะคนอื่นอาจดึงไปแล้ว อันที่ติด tag อยู่ก็เหมือนกัน ต้องเอา tag ออกก่อน',
        'ข้อความ วันที่ และไฟล์เหมือนเดิม แต่ commit จะได้ ID ใหม่ ถ้าอยากดูของเก่า `git reflog main` ยังมีอยู่',
        'Commit นับว่าผิดเมื่ออีเมลไม่ตรงกับ account ที่ repo ใช้อยู่ตอนนี้ กด “ตรวจทุก commit” เพื่อตรวจใหม่ทั้งหมด แล้วจะถามเรื่องอีเมลที่ไม่รู้จักอีกครั้งด้วย',
      ],
    },
    {
      id: 'email',
      name: 'Key กับอีเมล',
      text: [
        'Key บอกว่าใครเป็นคน push ส่วนอีเมลบอกว่า commit เป็นของใคร การเชื่อมต่อพิสูจน์ได้แค่ key',
        'PushAs เลยถามหนึ่งครั้งว่าอีเมลนี้อยู่ใน account เดียวกับ key ไหม ถ้าไม่ใช่ git host จะไม่นับว่า commit นั้นเป็นของคุณ',
        'ใช้ key ที่มีอยู่แล้วได้ ตัวที่ gh ตั้งไว้ให้ก็ได้ แต่ account ที่สองใน git host เดียวกันต้องมี key ของตัวเอง PushAs จำแค่ว่า key อยู่ที่ไหน ไม่ได้ copy ไปเก็บ ส่วน key ที่ PushAs สร้างให้จะไม่มี passphrase อย่าส่งไฟล์นี้ให้ใคร',
      ],
    },
    {
      id: 'sign',
      name: 'ลายเซ็นบน commit',
      text: [
        'Git เชื่อชื่อกับอีเมลที่อยู่ใน commit เสมอ ใครจะใส่ชื่อคุณก็ได้ แต่ลายเซ็นทำจาก key ของคุณ คนอื่นเลยทำแทนไม่ได้ และ git host บอกได้ว่า commit นี้เป็นของคุณจริง',
        'Key ที่ใช้ push อย่างเดียวยังไม่พอ มันเหมือนบัตรเปิดประตูเข้า repo แต่ไม่ได้บอกว่า commit ที่ถือเข้าไปเป็นของใคร ส่วนลายเซ็นอยู่บน commit ทุกอัน เหมือนเซ็นชื่อท้ายเอกสาร',
        'วิธีเปิด: กดที่ account แล้วกดลายเซ็น จากนั้นเปิดสวิตช์ git จะเซ็น commit ใหม่ทุกอันของ account นั้นด้วย SSH key เดิม ไม่ว่าจะ commit จาก terminal หรือ editor ไหน ถ้าใช้ GitHub ต้องเพิ่ม key เดิมอีกครั้ง โดยเลือก Key type เป็น Signing Key ถึง gh จะเคยเพิ่มให้แล้วก็ตาม ส่วน GitLab กับ Bitbucket ใช้ key ที่มีอยู่ได้เลย และใน Codeberg กับ Gitea ให้กด Verify ข้าง key หนึ่งครั้ง',
        'ถ้ามี GPG key อยู่แล้ว เลือก GPG ในหน้าต่างนั้นได้ PushAs จะหยิบ key ที่มีอีเมลของ account ให้ และพาไปเพิ่มใน host ถ้า key มี passphrase GnuPG จะถามในหน้าต่างของมันเอง',
        'ไม่เปิดก็ได้ commit กับ push ทำได้เหมือนเดิม ยกเว้น repo ที่บังคับให้เซ็น ใน History ดูได้ว่า commit ไหนเซ็นด้วย key ของใคร และจะเตือนถ้าเป็น key ของ account อื่น ส่วน commit เก่าจะเหมือนเดิม',
      ],
    },
    {
      id: 'lost',
      group: 'เมื่อมีปัญหา',
      name: 'เมื่อของถูกย้ายที่',
      text: [
        'ถ้าย้ายหรือเปลี่ยนชื่อ repo, folder ที่ตั้ง account อัตโนมัติ หรือ SSH key PushAs จะตามหาเองแล้วบอกว่าเจอที่ไหน โดยหาแถวที่เดิมกับใน folder อื่นๆ ของคุณ',
        'อะไรที่หาไม่เจอจะบอกจำนวนไว้ด้านบน กดเพื่อชี้ที่ใหม่หรือเลิกใช้ ส่วน repo บน drive ที่ถอดอยู่ แค่ต่อกลับก็ใช้ได้เหมือนเดิม',
        'ถ้ามี key ตัวอื่นมาอยู่แทนที่ตัวเดิม PushAs จะให้เช็คการเชื่อมต่อใหม่ ถ้าไฟล์ตั้งค่าของ PushAs เองหายไป ก็จะสร้างกลับมาให้',
      ],
    },
    {
      id: 'trouble',
      name: 'เวลาใช้ไม่ได้',
      text: [
        'PushAs ใช้ git ที่อยู่ในเครื่อง ถ้ายังไม่มี ตอนเปิดจะมีปุ่มให้ติดตั้ง พอลงเสร็จก็ไปต่อให้เอง ถ้ามันยังไม่รู้ ให้ปิดแล้วเปิด PushAs ใหม่',
        'ถ้า git บอกว่า `empty ident name` แปลว่า repo นั้นยังไม่มี account และคุณเปิดห้าม commit ไว้ เลือก account ให้มันก่อน',
        'บรรทัดสีส้มใต้ repo บอกว่ามีอะไรขวางอยู่ เช่น repo ตั้งค่าของตัวเองไว้ หรือ remote เป็น https:// กดปุ่มท้ายบรรทัดเพื่อแก้ ถ้าต้องลบอะไรจะถามก่อน',
        'ถ้า host ไม่รู้จัก key ให้ copy public key จากการ์ด account ไปใส่ใน host พอกลับมาที่หน้าต่าง PushAs จะเช็คใหม่ให้เอง ส่วน key ที่มี passphrase ต้องปลดล็อกหนึ่งครั้งด้วย `ssh-add`',
        'บางเน็ตปิด SSH ไว้ ถ้าเป็น GitHub, GitLab หรือ Bitbucket PushAs จะเปลี่ยนไปใช้ port 443 เองด้วย key เดิม กดปุ่มกลมบน account เพื่อลอง port ปกติอีกครั้ง ถ้า host ยังไม่ตอบ ลองดูเน็ตหรือ VPN',
        'ถ้าเป็นเรื่องอื่น กด “แจ้งปัญหา” ในตั้งค่า จะเปิดหน้า GitHub พร้อมข้อความที่คุณเขียนกับ error โดยเอาชื่อ อีเมล repo และ folder ออกให้แล้ว คุณได้ดูทั้งหมดก่อน และเป็นคนกดส่งเอง',
      ],
    },
    {
      id: 'gh',
      name: 'GitHub CLI',
      text: [
        'คำสั่งที่ขึ้นต้นด้วย gh เช่น เปิด pull request จะใช้ account ที่ login ไว้ใน gh เสมอ PushAs ไม่ได้ไปเปลี่ยนตรงนี้',
        'รัน `gh auth status` เพื่อดูว่าตอนนี้เป็น account ไหน ถ้าจะเปลี่ยนให้รัน `gh auth switch`',
      ],
    },
    {
      id: 'keys',
      group: 'ตัวแอป',
      name: 'คำสั่งและคีย์ลัด',
      text: [
        'กด Ctrl หรือ Cmd กับ K แล้วพิมพ์สิ่งที่ต้องการ จะเป็นชื่อ repo, branch, หน้าตั้งค่า หรือสิ่งที่อยากทำ เช่น stash ก็ได้ เลือกด้วยลูกศรแล้วกด Enter',
        'ถ้าเปิดหน้าต่างของ repo อยู่ คำสั่งของ repo นั้นจะขึ้นก่อน พิมพ์เป็นภาษาอังกฤษก็เจอ',
        'กด Ctrl หรือ Cmd กับ / เพื่อดูคีย์ลัดทั้งหมด กดปุ่มไหน ปุ่มนั้นบนจอจะยุบลงตาม',
      ],
    },
    {
      id: 'shim',
      name: 'เปิดจาก terminal',
      text: [
        'เปิดสวิตช์ “เปิดจาก terminal” ในตั้งค่า แล้วพิมพ์ `pushas .` ใน folder ไหนก็ได้ repo นั้นจะเปิดขึ้นมาที่นี่ ถ้ายังไม่มีในรายการก็จะเพิ่มให้',
        'จะไปอีกทางก็ได้ กด Terminal ด้านบนของ repo แล้ว terminal จะเปิดใน folder นั้น',
      ],
    },
    {
      id: 'look',
      name: 'หน้าตาและเสียง',
      text: [
        'icon เหนือรายการใช้เปลี่ยนเป็นแบบแถว แบบการ์ด หรือจัดกลุ่มตามเจ้าของ ปุ่มข้างช่องค้นหาใช้เรียงตามชื่อ commit ล่าสุด หรือ tag หรือจะลาก repo ไปวางเองก็ได้ แล้วเลือก “ลำดับของฉัน” เมื่ออยากกลับมา ส่วน icon ของแอป พื้นหลัง โหมดสว่างหรือมืด และภาษา อยู่ที่ “หน้าตา” ในตั้งค่า ชี้ที่ icon หรือพื้นหลังเพื่อลองดูก่อนได้',
        'บน Mac มี PushAs อยู่บนแถบเมนูด้วย ปิดหน้าต่างแล้วก็ยังอยู่ จุดเป็นสีส้มเมื่อมี commit ผิดที่ยังแก้ได้ ปิดได้ใน “หน้าตา”',
        '“เสียง” ในตั้งค่าเป็นล้อหมุน ดันไปด้านข้างเพื่อปรับความดัง สุดทางซ้ายคือปิด บนเครื่องเล่นแผ่น กดที่แผ่นเพื่อเล่น จับหมุนเพื่อกรอ กดปุ่มตรงมุมแล้วแอปจะเป็นสีของแผ่นนั้น',
      ],
    },
    {
      id: 'storage',
      name: 'พื้นที่',
      text: [
        'ดูได้ว่าแต่ละโปรเจกต์กินที่เท่าไร เป็นประวัติ git เท่าไร และเป็นของที่ติดตั้งหรือ build ใหม่ได้เท่าไร',
        'หน้านี้อ่านขนาดอย่างเดียว ไม่ลบอะไรเลย',
      ],
    },
    {
      id: 'move',
      name: 'ย้ายไปเครื่องอื่น',
      text: [
        '“ย้าย account ไปเครื่องอื่น” ในตั้งค่า จะเก็บ account กับ folder ทั้งหมดลงไฟล์เดียว ในไฟล์มีชื่อ อีเมล และ host แต่ไม่มี SSH key',
        'ที่อีกเครื่อง เปิดไฟล์นั้นใน PushAs แล้วเลือกว่าจะเพิ่ม account ไหน แต่ละตัวจะได้ key ใหม่ของเครื่องนั้น จากนั้นค่อยเอา key ไปเพิ่มที่ host',
      ],
    },
    {
      id: 'update',
      name: 'อัปเดต',
      text: [
        'PushAs จะดูว่ามีเวอร์ชันใหม่ไหมตอนเปิด และทุกชั่วโมงหลังจากนั้น กดอัปเดตแล้วมันจะติดตั้ง เปิดใหม่ และบอกว่ามีอะไรเปลี่ยน ถ้ากดไว้ก่อน จะรออยู่ที่มุมขวาบน',
        'ติดตั้งเฉพาะเวอร์ชันที่เซ็นด้วย key ของ PushAs เท่านั้น กดเลขเวอร์ชันที่มุมขวาบนเพื่อดูว่ามีอะไรเปลี่ยน หรือเช็คตัวใหม่ได้ทันที',
      ],
    },
    {
      id: 'data',
      name: 'ข้อมูลของคุณ',
      text: [
        'ทุกอย่างอยู่ในเครื่องนี้ PushAs ไม่มี server และไม่เก็บรหัสผ่านหรือ token จะคุยกับ git host เฉพาะเรื่องที่คุณกด เช่น Fetch หรือ Push ที่ทำเองมีแค่ถาม GitHub ว่าเวอร์ชันล่าสุดคืออะไร ถาม host ว่าใครล็อกไฟล์ไหนใน repo ที่ใช้ Git LFS และ fetch ถ้าคุณเปิดไว้',
        'ก่อนถอน PushAs ให้ตั้งทุก repo เป็น “ไม่มี account” และเอา folder อัตโนมัติออกก่อน เพราะถ้า folder ตั้งค่าหายไป git จะกลับไปใช้ค่ากลางของเครื่องโดยไม่เตือน',
      ],
    },
  ],
}
