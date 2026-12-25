import type { Language } from './i18n.svelte'

/** `code` between backticks. The pictures for each id are in HelpDialog. */
type Topic = { id: string; name: string; text: string[] }

export const help: Record<Language, Topic[]> = {
  en: [
    {
      id: 'start',
      name: 'Start here',
      text: [
        'Add an account, connect its key, add the folder you keep code in, then choose an account on each repo.',
        "After that there's nothing to switch. Git picks the right account in every repo by itself.",
      ],
    },
    {
      id: 'commits',
      name: 'Commits and pushes',
      text: [
        'The account is saved in the repo itself: the name and email for commits, and the key for pushes. It works while PushAs is closed.',
        "A repo without an account uses this computer's default. The list shows which email that is.",
      ],
    },
    {
      id: 'agents',
      name: 'AI agents and editors',
      text: [
        'They need no setup. Anything that runs git gets the account of the repo it is in.',
        "The exception is a tool that sets its own identity, for example with `git -c user.email=…` or `GIT_SSH_COMMAND`. That wins over PushAs, so tell your agent not to. It can run `git config user.email` to see who it will commit as.",
      ],
    },
    {
      id: 'email',
      name: 'Connected, but as who?',
      text: [
        'The key decides who pushes. The email decides whose commit it is. They are separate, and a connection only proves the key.',
        "That's why PushAs asks once whether the email belongs to the same account. If it doesn't, your git host won't link the commits to you.",
      ],
    },
    {
      id: 'keys',
      name: 'SSH keys',
      text: [
        'You can use a key you already have, also the one gh set up. A key belongs to one account on a git host, so a second account there needs its own.',
        'PushAs remembers where a key is and never copies it. Keys it creates have no passphrase, so keep the file to yourself.',
      ],
    },
    {
      id: 'orange',
      name: 'Dots and colors',
      text: [
        'Each column is a day and the dots are your commits, in the color of the account. Orange always means something is worth a look: a commit made with another of your emails, a repo without an account, or an email you have not confirmed.',
        "Year shows one square per day, in the color of the account you used most. An orange mark means some commits that day were wrong. Click a day in either view to see its repos and commits. Teammates' commits are not counted.",
      ],
    },
    {
      id: 'graph',
      name: 'Git graph',
      text: [
        'Click a repo in a day, or the branch icon in the list. Here a color is a branch, not an account, but orange still means the wrong account. Small dots are merges. Click a commit for its description and files, and a file to find every commit that changed it.',
        'Search looks in messages, descriptions, people, days like `2026-12-25`, branches and commit IDs. For a file, type a name with a dot or a slash, like `App.svelte` or `src/`. Enter goes to the next match, Shift+Enter back, Esc clears.',
        'It shows the latest 3,000 commits and only reads. Nothing in your repo changes.',
      ],
    },
    {
      id: 'submodules',
      name: 'Submodules and monorepos',
      text: [
        "A submodule is a repo of its own, so it has its own account. If one isn't listed yet, PushAs tells you under the main repo and adds it with one click.",
        'A worktree uses the account of its repo. A monorepo with a single .git folder has one account for everything in it.',
      ],
    },
    {
      id: 'clone',
      name: 'New repos',
      text: [
        "A repo you just cloned or created uses this computer's default until you add it. Choose the same folder again with Add folder, and only the new ones show up.",
        'PushAs looks four folders deep and skips hidden folders and node_modules. Remotes that start with https:// go over SSH once a repo has an account.',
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
      id: 'fix',
      name: 'Fix a wrong commit',
      text: [
        "Choosing an account changes the commits you make from now on. PushAs never rewrites old ones.",
        "If the last commit has the wrong email and you haven't pushed it, choose the right account, then run `git commit --amend --reset-author --no-edit`.",
      ],
    },
    {
      id: 'trouble',
      name: "When it won't connect",
      text: [
        "If the host doesn't know the key, copy the public key from the account card, add it on the host, then check again.",
        'If the key has a passphrase, run `ssh-add` first. If the host never answers, check your network or VPN. Some offices block SSH.',
      ],
    },
    {
      id: 'storage',
      name: 'Storage',
      text: [
        'Shows how much disk space each project takes, and how much of it is git history or things you can install and build again.',
        'It only reads sizes and never deletes anything.',
      ],
    },
    {
      id: 'data',
      name: 'Your data',
      text: [
        'Everything stays on this computer. PushAs has no server and saves no passwords or tokens.',
        "Before you uninstall it, set every repo to No account. If the settings folder disappears first, git goes back to this computer's default without a warning.",
      ],
    },
  ],
  th: [
    {
      id: 'start',
      name: 'เริ่มตรงนี้',
      text: [
        'เพิ่ม account เชื่อมต่อ key เพิ่ม folder ที่เก็บ code แล้วเลือก account ให้แต่ละ repo',
        'จากนั้นไม่ต้องสลับอะไรอีกเลย เข้า repo ไหน git ก็ใช้ account ของ repo นั้นเอง',
      ],
    },
    {
      id: 'commits',
      name: 'Commit และ push',
      text: [
        'Account ถูกบันทึกไว้ในตัว repo เอง ทั้งชื่อกับอีเมลที่ใช้ commit และ key ที่ใช้ push ถึงปิด PushAs อยู่ก็ยังทำงาน',
        'ส่วน repo ที่ยังไม่มี account จะใช้ค่ากลางของเครื่อง ดูได้ในรายการว่าเป็นอีเมลไหน',
      ],
    },
    {
      id: 'agents',
      name: 'AI agent และ editor',
      text: [
        'ไม่ต้องตั้งค่าอะไรเพิ่ม โปรแกรมไหนที่สั่ง git ก็ได้ account ของ repo ที่มันอยู่ไปเอง',
        'ยกเว้นโปรแกรมที่ตั้งตัวตนเอง เช่น `git -c user.email=…` หรือ `GIT_SSH_COMMAND` แบบนี้จะทับค่าของ PushAs เลยควรสั่ง agent ไว้ว่าอย่าทำ ถ้าอยากรู้ว่าจะ commit เป็นใคร ให้มันรัน `git config user.email` ดูก่อนได้',
      ],
    },
    {
      id: 'email',
      name: 'เชื่อมต่อแล้ว แต่เป็นใคร',
      text: [
        'Key บอกว่าใครเป็นคน push ส่วนอีเมลบอกว่า commit เป็นของใคร สองอย่างนี้แยกกัน และการเชื่อมต่อพิสูจน์ได้แค่ key',
        'PushAs เลยถามคุณหนึ่งครั้งว่าอีเมลนี้อยู่ใน account เดียวกับ key ไหม ถ้าไม่ใช่ git host จะไม่นับว่า commit นั้นเป็นของคุณ',
      ],
    },
    {
      id: 'keys',
      name: 'SSH key',
      text: [
        'ใช้ key ที่มีอยู่แล้วได้ รวมถึงตัวที่ gh ตั้งไว้ให้ด้วย แต่ใน git host เดียวกัน key หนึ่งตัวเป็นของ account เดียว ถ้ามี account ที่สองก็ต้องมี key อีกตัว',
        'PushAs จำแค่ว่า key อยู่ที่ไหน ไม่ได้ copy ไปเก็บ ส่วน key ที่ PushAs สร้างให้จะไม่มี passphrase อย่าส่งไฟล์นี้ให้ใคร',
      ],
    },
    {
      id: 'orange',
      name: 'จุดและสี',
      text: [
        'หนึ่งแถวตั้งคือหนึ่งวัน จุดคือ commit ของคุณตามสีของ account ส่วนสีส้มแปลว่าควรเข้าไปดูเสมอ เช่น commit ด้วยอีเมลอื่นของคุณ repo ที่ยังไม่มี account หรืออีเมลที่ยังไม่ได้ยืนยัน',
        'แบบทั้งปีมีวันละช่อง ใช้สีของ account ที่ commit เยอะสุด จุดส้มที่มุมแปลว่าวันนั้นมีบาง commit ผิด account กดที่วันไหนก็ได้ทั้งสองแบบ เพื่อดูว่าทำ repo ไหน commit อะไรบ้าง ส่วน commit ของคนอื่นไม่ถูกนับ',
      ],
    },
    {
      id: 'graph',
      name: 'Git graph',
      text: [
        'เปิดได้จากชื่อ repo ในแผงของแต่ละวัน หรือ icon กิ่งไม้ในรายการ ในหน้านี้สีคือ branch ไม่ใช่ account แต่สีส้มยังแปลว่าผิด account เหมือนเดิม จุดเล็กคือ merge กดที่ commit เพื่อดูคำอธิบายกับไฟล์ที่แก้ แล้วกดที่ไฟล์เพื่อหาทุก commit ที่เคยแก้ไฟล์นั้น',
        'ค้นได้จากข้อความ คำอธิบาย ชื่อคน วันที่แบบ `2026-12-25` ชื่อ branch และ ID ของ commit ถ้าจะหาไฟล์ ให้พิมพ์ชื่อที่มีจุดหรือ / เช่น `App.svelte` หรือ `src/` กด Enter ไปอันถัดไป Shift+Enter ย้อนกลับ Esc ล้างคำค้น',
        'แสดง 3,000 commit ล่าสุด และอ่านอย่างเดียว ไม่แก้อะไรใน repo ของคุณ',
      ],
    },
    {
      id: 'submodules',
      name: 'Submodule และ monorepo',
      text: [
        'Submodule เป็น repo แยกของมันเอง เลยมี account แยกด้วย ถ้ามีตัวไหนยังไม่อยู่ในรายการ PushAs จะเตือนไว้ใต้ repo แม่ กดครั้งเดียวก็เพิ่มได้',
        'Worktree ใช้ account ตาม repo ของมัน ส่วน monorepo ที่มี .git อันเดียวจะใช้ account เดียวทั้งก้อน',
      ],
    },
    {
      id: 'clone',
      name: 'Repo ใหม่',
      text: [
        'Repo ที่เพิ่ง clone หรือเพิ่งสร้างจะใช้ค่ากลางของเครื่องไปก่อน จนกว่าคุณจะเพิ่มเข้ามา กดเพิ่ม folder แล้วเลือก folder เดิม จะขึ้นมาเฉพาะตัวใหม่',
        'PushAs หาลึกลงไป 4 ชั้น โดยข้าม folder ที่ซ่อนอยู่กับ node_modules และพอ repo มี account แล้ว remote ที่ขึ้นต้นด้วย https:// จะวิ่งผ่าน SSH แทน',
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
      id: 'fix',
      name: 'แก้ commit ที่ผิด account',
      text: [
        'การเลือก account มีผลกับ commit ใหม่เท่านั้น PushAs ไม่แก้ commit เก่าให้',
        'ถ้า commit ล่าสุดใช้อีเมลผิดและยังไม่ได้ push ให้เลือก account ที่ถูกก่อน แล้วรัน `git commit --amend --reset-author --no-edit`',
      ],
    },
    {
      id: 'trouble',
      name: 'เชื่อมต่อไม่ได้',
      text: [
        'ถ้า host ไม่รู้จัก key ให้ copy public key จากการ์ด account ไปใส่ใน host แล้วเช็คใหม่',
        'ถ้า key มี passphrase ให้รัน `ssh-add` ก่อน แต่ถ้า host ไม่ตอบเลย ลองดูเน็ตหรือ VPN บางออฟฟิศบล็อก SSH ไว้',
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
      id: 'data',
      name: 'ข้อมูลของคุณ',
      text: [
        'ทุกอย่างอยู่ในเครื่องนี้ PushAs ไม่มี server และไม่เก็บรหัสผ่านหรือ token',
        'ก่อนถอน PushAs ให้ตั้งทุก repo เป็น “ไม่มี account” ก่อน เพราะถ้า folder ตั้งค่าหายไป git จะกลับไปใช้ค่ากลางของเครื่องโดยไม่เตือน',
      ],
    },
  ],
}
