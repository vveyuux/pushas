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
        'Add an account, connect its key, add the folder you keep code in, and choose. After that there is nothing to switch.',
        'The account is saved in the repo itself, so it works while PushAs is closed. Remotes that start with https:// go over SSH from then on.',
        "A repo without one uses this computer's default email, and the list shows which. Assign all gives every listed repo without one the same account, and asks you first.",
      ],
    },
    {
      id: 'begin',
      name: 'Start a new project',
      text: [
        'Press Add repos, then Folder on this computer, and choose a project that has no git yet. Choose its account and press Initialize. The first commit is up to you: turn it on, or let PushAs make it with the first push.',
        "Files named like passwords and keys, such as `.env`, stay out, and so does what can be installed or built again, such as `node_modules`. The window lists them before anything happens. PushAs doesn't look for passwords inside other files.",
        'To publish it, make an empty repo on your git host, then press Push. On GitHub the form is filled in already, as a private repo. A repo that has no remote yet has a button for this in the list.',
      ],
    },
    {
      id: 'clone',
      name: 'Add or clone a repo',
      text: [
        'Press Add repos. For what is on this computer, choose a folder. Open the folders in it to pick single repos, or take all of them with the round button. You can also drag folders onto the window.',
        "For a repo that isn't here yet, choose Clone a repo. Paste its link, or the whole `git clone` line, then check the account and the place it goes. Commits and pushes there use that account from then on.",
        'If there is a folder with that name already, PushAs offers to connect that one instead.',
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
        "A submodule has its own account. If one isn't listed yet, PushAs says so under the main repo and adds it with one click.",
        'A worktree uses the account of its repo. A monorepo with a single .git folder has one account for everything in it.',
      ],
    },
    {
      id: 'remove',
      name: 'Remove a repo',
      text: [
        'Press the cross on its row and choose how much goes: only the row here, its git too, or the whole folder.',
        'For the last two PushAs asks again, and first counts the commits that are pushed nowhere and the files you have not committed. Everything goes to the trash of your computer, so you can still take it back.',
        'Git from the trash is called `shop.git`. Put it back in the folder and call it `.git`.',
      ],
    },
    {
      id: 'changes',
      group: 'In a repo',
      name: 'Changes and commits',
      text: [
        'Click the name of a repo. Changes lists every file that is different from the last commit, and follows along while you work in your editor. Click a file to see what changed in it.',
        'The button with < > opens the repo or the file in your editor. If you have more than one, PushAs asks once which one you use. Settings, Editor changes it, to any app you like.',
        'The plus stages a whole file, or only one part of it. When nothing is staged, the button takes everything. The account and email this commit gets are right above the message.',
        'Discard sends the file as it is now to the trash of your computer, so you can still get it back. Change the last commit works until you push it.',
        'With the keyboard, the arrows go through the files, the space bar stages one, and Ctrl or Cmd with Enter commits.',
      ],
    },
    {
      id: 'push',
      name: 'Fetch, pull and push',
      text: [
        'Fetch asks the host what is new, and changes no files. The round arrows above the list do it for every repo at once. The number on Pull or Push says how many commits are waiting. Each repo goes with its own account.',
        'Commits with the wrong account come first: fix them, then push, because after that they stay that way. PushAs never forces a push, so nothing on the host is written over.',
        "Pull writes over nothing of yours. That goes for files git doesn't know too, such as `.env`: PushAs stops, and tells you which one to rename first. If both sides changed the same lines, press Resolve it here.",
        'If the host says no, the message has a button for the way out, such as another account of yours that can push there.',
      ],
    },
    {
      id: 'branch',
      name: 'Branches and tags',
      text: [
        'The branches, remotes and tags of a repo are on the left of its window. In a small window, press the name of the branch at the top. Double-click a branch to switch to it.',
        'The three dots next to a name, or a right click, show what you can do with it: merge, rebase, rename, delete, push a tag, or open a pull request on your host.',
        "What you changed comes along when you switch. If it can't, PushAs offers to stash it first.",
        'Rebase only moves commits that are on no host yet. Before you delete a branch, PushAs says how many commits only it has, and Undo in the message brings it back.',
      ],
    },
    {
      id: 'stash',
      name: 'Stashes',
      text: [
        'A stash puts everything you changed aside, new files too, and your files are as in the last commit again. Press the tray at the top of the window, and give it a name if you like.',
        'Click a stash on the left to see what is in it. Pop puts it back and takes it off the list. Apply puts it back and keeps it.',
        'If you drop the wrong one, press Undo in the message.',
      ],
    },
    {
      id: 'clash',
      name: 'Conflicts',
      text: [
        "When both sides changed the same lines, git can't choose for you. It happens in a merge, rebase, cherry-pick, revert, pull or stash. PushAs shows both, one above the other, with the name of the branch each is from.",
        'Choose Ours, Theirs, Both or Neither for every place. Or change the file in your editor, then press Mark as resolved.',
        'When all files are done, press Continue. Abort takes you back to how it was before it began.',
      ],
    },
    {
      id: 'graph',
      name: 'History',
      text: [
        "Click a repo's dots in the list, or History in its window. Here a color is a branch, but orange still means the wrong account. A ring is a commit by someone else.",
        'Click a commit for its description and files, and a file to see what changed in it. The three dots have the rest: a new branch or tag there, cherry-pick, revert, and reset. Reset keeps your files, and only takes back what is on no host yet.',
        'Search finds messages, people, branches, commit IDs, days like `2026-12-25`, and files like `App.svelte` or `src/`. It looks through the commits it has read, 3,000 at a time. Search older commits goes further back.',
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
        '`empty ident name` means the repo has no account, and you told git to stop such commits. Choose an account for it.',
        'An orange line under a repo tells what is in its way, such as settings of its own or a remote that uses https://. The button behind it solves that, and asks first when it takes something out.',
        "If the host doesn't know the key, copy the public key from the account card and add it there. When you come back, PushAs checks again by itself. A key with a passphrase has to be unlocked once with `ssh-add`.",
        'Some networks block SSH. On GitHub, GitLab and Bitbucket, PushAs then goes through port 443 by itself. If a host still never answers, check your connection or VPN.',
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
      id: 'look',
      group: 'The app',
      name: 'Look and sound',
      text: [
        'The icons above the list show it as rows, as cards, or by owner. Appearance in Settings has the app icon, background, theme and language. Point at an icon or a background to try it.',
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
        'Everything stays on this computer. PushAs has no server and saves no passwords or tokens. It talks to your git host only for what you press, such as Fetch or Push. By itself, it only asks GitHub which version is the latest.',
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
        'เพิ่ม account เชื่อมต่อ key เพิ่ม folder ที่เก็บโค้ด แล้วเลือก account ให้แต่ละ repo เท่านี้ก็ไม่ต้องสลับอะไรอีกเลย',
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
        'ถ้าจะ publish ให้สร้าง repo เปล่าใน git host แล้วกด Push ถ้าเป็น GitHub ฟอร์มจะกรอกไว้ให้แล้ว และตั้งเป็น private ส่วน repo ที่ยังไม่มี remote จะมีปุ่มนี้ให้ในรายการ',
      ],
    },
    {
      id: 'clone',
      name: 'เพิ่มหรือ clone repo',
      text: [
        'กด “เพิ่ม repo” ถ้ามีอยู่ในเครื่องแล้วให้เลือก folder กดเปิด folder ข้างในเพื่อเลือก repo ทีละตัว หรือกดปุ่มกลมเพื่อเอาทั้งหมด จะลาก folder มาวางบนหน้าต่างเลยก็ได้',
        'ถ้ายังไม่มีในเครื่อง ให้เลือก “Clone repo” วางลิงก์ หรือวาง `git clone` มาทั้งบรรทัดก็ได้ แล้วดูว่า account กับที่เก็บถูกไหม จากนั้น commit และ push ในนั้นจะใช้ account นี้',
        'ถ้ามี folder ชื่อนั้นอยู่แล้ว PushAs จะให้ต่อกับ folder นั้นแทน',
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
        'Submodule มี account ของตัวเอง ถ้าตัวไหนยังไม่อยู่ในรายการ PushAs จะเตือนไว้ใต้ repo แม่ กดครั้งเดียวก็เพิ่มได้',
        'Worktree ใช้ account ตาม repo ของมัน ส่วน monorepo ที่มี .git อันเดียวจะใช้ account เดียวทั้งก้อน',
      ],
    },
    {
      id: 'remove',
      name: 'เอา repo ออก',
      text: [
        'กดกากบาทที่แถวของมัน แล้วเลือกว่าจะเอาออกแค่ไหน: แค่แถวในรายการ เอา git ออกด้วย หรือลบทั้ง folder',
        'สองอย่างหลังจะถามอีกครั้ง และนับให้ก่อนว่ามี commit ที่ยังไม่ได้ push กับไฟล์ที่ยังไม่ได้ commit เท่าไร ทุกอย่างย้ายไปถังขยะของเครื่อง เปลี่ยนใจแล้วหยิบกลับมาได้',
        'git ที่อยู่ในถังขยะจะชื่อ `shop.git` วางกลับใน folder แล้วตั้งชื่อว่า `.git` ก็ใช้ต่อได้',
      ],
    },
    {
      id: 'changes',
      group: 'ใน repo',
      name: 'แก้ไฟล์แล้ว commit',
      text: [
        'กดที่ชื่อ repo แท็บ Changes จะบอกทุกไฟล์ที่ต่างไปจาก commit ล่าสุด และตามไปเรื่อยๆ ระหว่างที่คุณแก้ใน editor กดที่ไฟล์เพื่อดูว่าแก้อะไรไป',
        'ปุ่ม < > เปิด repo หรือไฟล์ใน editor ของคุณ ถ้ามีหลายตัว PushAs จะถามครั้งเดียวว่าใช้ตัวไหน เปลี่ยนทีหลังได้ใน ตั้งค่า > Editor จะเลือกแอปไหนก็ได้',
        'กดบวกเพื่อ stage ทั้งไฟล์ หรือ stage แค่บางส่วนก็ได้ ถ้ายังไม่ได้ stage อะไร ปุ่ม commit จะเอาไปทั้งหมด ส่วน account กับอีเมลที่ commit นี้จะใช้ อยู่เหนือช่องข้อความ',
        'กด “ทิ้งที่แก้” แล้วไฟล์แบบที่เป็นอยู่ตอนนี้จะไปอยู่ในถังขยะของเครื่อง หยิบกลับมาได้ ส่วน “แก้ commit ล่าสุด” ใช้ได้จนกว่าจะ push',
        'ใช้คีย์บอร์ดก็ได้ ลูกศรเลื่อนไปทีละไฟล์ space bar คือ stage และ Ctrl หรือ Cmd กับ Enter คือ commit',
      ],
    },
    {
      id: 'push',
      name: 'Fetch, pull และ push',
      text: [
        'Fetch คือถาม host ว่ามีอะไรใหม่ โดยยังไม่แตะไฟล์ของคุณ ปุ่มลูกศรวนเหนือรายการจะถามให้ทุก repo พร้อมกัน เลขบนปุ่ม Pull หรือ Push บอกว่ามีกี่ commit รออยู่ และแต่ละ repo ใช้ account ของตัวเอง',
        'ถ้ามี commit ผิด account จะให้แก้ก่อนแล้วค่อย push เพราะ push ไปแล้วจะแก้ไม่ได้ PushAs ไม่เคย push แบบ force ของบน host จึงไม่โดนทับ',
        'ตอน pull ไฟล์ของคุณก็ไม่โดนทับ รวมถึงไฟล์ที่ git ไม่ได้เก็บ เช่น `.env` ถ้าชื่อชนกัน PushAs จะหยุดก่อน แล้วบอกว่าต้องเปลี่ยนชื่อไฟล์ไหน ถ้าแก้บรรทัดเดียวกันทั้งสองฝั่ง ให้กด “แก้ที่นี่”',
        'ถ้า host ไม่ยอมรับ ในข้อความจะมีปุ่มให้ไปต่อ เช่น เปลี่ยนไปใช้ account อื่นของคุณที่ push ได้',
      ],
    },
    {
      id: 'branch',
      name: 'Branch และ tag',
      text: [
        'Branch, remote และ tag ของ repo อยู่ทางซ้ายของหน้าต่าง ถ้าหน้าต่างแคบ ให้กดที่ชื่อ branch ด้านบน ดับเบิลคลิกที่ branch เพื่อ switch ไป',
        'กดจุดสามจุดข้างชื่อ หรือคลิกขวา จะเห็นว่าทำอะไรได้บ้าง เช่น merge, rebase, เปลี่ยนชื่อ, ลบ, push tag หรือเปิด pull request บน host',
        'ตอน switch ที่แก้ไว้จะตามไปด้วย ถ้าตามไปไม่ได้ PushAs จะให้ stash ไว้ก่อน',
        'Rebase ย้ายเฉพาะ commit ที่ยังไม่อยู่บน host ไหน ส่วนตอนลบ branch จะบอกก่อนว่ามีกี่ commit ที่อยู่แค่ในนั้น ลบผิดก็กด “เอากลับมา” ในข้อความได้',
      ],
    },
    {
      id: 'stash',
      name: 'Stash',
      text: [
        'Stash คือเก็บทุกอย่างที่แก้ไว้ก่อน รวมไฟล์ใหม่ด้วย แล้วไฟล์จะกลับไปเหมือน commit ล่าสุด กดรูปถาดด้านบนของหน้าต่าง จะตั้งชื่อไว้ด้วยก็ได้',
        'กดที่ stash ทางซ้ายเพื่อดูว่าข้างในมีอะไร Pop คือเอากลับมาแล้วลบออกจากรายการ ส่วน Apply คือเอากลับมาแต่ยังเก็บไว้',
        'ถ้า drop ผิดตัว กด “เอากลับมา” ในข้อความได้',
      ],
    },
    {
      id: 'clash',
      name: 'Conflict',
      text: [
        'ถ้าทั้งสองฝั่งแก้บรรทัดเดียวกัน git จะเลือกแทนคุณไม่ได้ เจอได้ทั้งตอน merge, rebase, cherry-pick, revert, pull และ stash PushAs จะวางสองฝั่งไว้ติดกัน พร้อมชื่อ branch ที่มา',
        'เลือกทีละจุดว่าจะเอา Ours, Theirs, ทั้งสอง หรือไม่เอาเลย จะไปแก้ใน editor ก็ได้ แล้วกลับมากด “แก้เสร็จแล้ว”',
        'พอครบทุกไฟล์ก็กด “ทำต่อ” ถ้าเปลี่ยนใจ กด Abort แล้วทุกอย่างจะกลับไปเหมือนก่อนเริ่ม',
      ],
    },
    {
      id: 'graph',
      name: 'History',
      text: [
        'กดที่แถบจุดของ repo ในรายการ หรือกด History ในหน้าต่างของมัน ในหน้านี้สีคือ branch แต่สีส้มยังแปลว่าผิด account เหมือนเดิม ส่วนวงแหวนคือ commit ของคนอื่น',
        'กดที่ commit เพื่อดูคำอธิบายกับไฟล์ กดที่ไฟล์เพื่อดูว่าแก้อะไรไป ที่เหลืออยู่ในปุ่มจุดสามจุด ทั้งแตก branch หรือติด tag ตรงนั้น, cherry-pick, revert และ reset โดย reset ไม่แตะไฟล์ของคุณ และย้อนได้เฉพาะ commit ที่ยังไม่อยู่บน host ไหน',
        'ค้นได้ทั้งข้อความ ชื่อคน branch ID ของ commit วันที่แบบ `2026-12-25` และไฟล์แบบ `App.svelte` หรือ `src/` โดยดูจาก commit ที่อ่านมาแล้ว ทีละ 3,000 อัน กด “หาใน commit ที่เก่ากว่า” เพื่อย้อนหาต่อ',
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
        'ถ้า git บอกว่า `empty ident name` แปลว่า repo นั้นยังไม่มี account และคุณเปิดห้าม commit ไว้ เลือก account ให้มันก่อน',
        'บรรทัดสีส้มใต้ repo บอกว่ามีอะไรขวางอยู่ เช่น repo ตั้งค่าของตัวเองไว้ หรือ remote เป็น https:// กดปุ่มท้ายบรรทัดเพื่อแก้ ถ้าต้องลบอะไรจะถามก่อน',
        'ถ้า host ไม่รู้จัก key ให้ copy public key จากการ์ด account ไปใส่ใน host พอกลับมาที่หน้าต่าง PushAs จะเช็คใหม่ให้เอง ส่วน key ที่มี passphrase ต้องปลดล็อกหนึ่งครั้งด้วย `ssh-add`',
        'บางเน็ตปิด SSH ไว้ ถ้าเป็น GitHub, GitLab หรือ Bitbucket PushAs จะเปลี่ยนไปใช้ port 443 เอง ถ้า host ยังไม่ตอบ ลองดูเน็ตหรือ VPN',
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
      id: 'look',
      group: 'ตัวแอป',
      name: 'หน้าตาและเสียง',
      text: [
        'icon เหนือรายการใช้เปลี่ยนเป็นแบบแถว แบบการ์ด หรือจัดกลุ่มตามเจ้าของ ส่วน icon ของแอป พื้นหลัง โหมดสว่างหรือมืด และภาษา อยู่ที่ “หน้าตา” ในตั้งค่า ชี้ที่ icon หรือพื้นหลังเพื่อลองดูก่อนได้',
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
        'ทุกอย่างอยู่ในเครื่องนี้ PushAs ไม่มี server และไม่เก็บรหัสผ่านหรือ token จะคุยกับ git host เฉพาะเรื่องที่คุณกด เช่น Fetch หรือ Push ที่ทำเองมีแค่ถาม GitHub ว่าเวอร์ชันล่าสุดคืออะไร',
        'ก่อนถอน PushAs ให้ตั้งทุก repo เป็น “ไม่มี account” และเอา folder อัตโนมัติออกก่อน เพราะถ้า folder ตั้งค่าหายไป git จะกลับไปใช้ค่ากลางของเครื่องโดยไม่เตือน',
      ],
    },
  ],
}
