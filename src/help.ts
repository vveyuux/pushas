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
      id: 'auto',
      name: 'Automatic accounts',
      text: [
        'Give a whole folder an account. Every repo in it uses that account. One you clone there later is ready right away and shows up by itself.',
        'A repo with its own account keeps it. Choose Same as its folder on its tag to go back.',
        'There you can also make git refuse commits in repos without an account. Git then says `empty ident name`.',
        'For new repos anywhere else, press Add folder and choose the same folder again. PushAs looks four folders deep.',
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
      id: 'orange',
      group: 'Your commits',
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
        "Press Fix in the repo's git graph. It puts the right name and email on commits you haven't pushed. The ones you pushed stay, because teammates may have them.",
        'Messages, dates and files stay the same, but the commits get new IDs. `git reflog main` still lists the old ones.',
        "A commit is wrong when its email isn't the one of the account its repo has now. Check every commit looks through all of them again, and asks again about emails it doesn't know.",
      ],
    },
    {
      id: 'graph',
      name: 'Git graph',
      text: [
        "Click a repo's dots in the list. Here a color is a branch, but orange still means the wrong account.",
        'Click a commit for its description and files, and a file to find every commit that changed it.',
        'Search finds messages, people, branches, commit IDs, days like `2026-12-25`, and files like `App.svelte` or `src/`. It looks through the commits it has read, 3,000 at a time. Search older commits goes further back.',
      ],
    },
    {
      id: 'email',
      group: 'If something is off',
      name: 'Keys and emails',
      text: [
        'The key decides who pushes. The email decides whose commit it is. A connection only proves the key.',
        "That's why PushAs asks once if the email belongs to the same account. If it doesn't, your git host won't link the commits to you.",
        'You can use a key you have, also the one gh set up. A second account on the same git host needs its own. PushAs remembers where a key is and never copies it. Keys it creates have no passphrase, so keep the file to yourself.',
      ],
    },
    {
      id: 'trouble',
      name: "When it won't work",
      text: [
        '`empty ident name` means the repo has no account, and you told git to stop such commits. Choose an account for it.',
        "If the host doesn't know the key, copy the public key from the account card, add it on the host, and check again.",
        'If the key has a passphrase, run `ssh-add` first. If the host never answers, check your network or VPN.',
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
        'Everything stays on this computer. PushAs has no server and saves no passwords or tokens. Checking for updates only asks GitHub which version is the latest.',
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
      id: 'auto',
      name: 'Account อัตโนมัติ',
      text: [
        'ตั้ง account ให้ทั้ง folder ได้ ทุก repo ในนั้นจะใช้ account นั้น ตัวที่ clone มาทีหลังก็ใช้ได้ทันที และขึ้นในรายการเอง',
        'Repo ที่ตั้ง account เองไว้แล้วยังใช้ตัวเดิม ถ้าอยากให้กลับไปตาม folder ให้เลือก “ตาม folder” ที่ป้ายของมัน',
        'ในหน้าเดียวกัน เปิดห้าม commit ใน repo ที่ยังไม่มี account ได้ด้วย พอไปเจอ git จะบอกว่า `empty ident name`',
        'Repo ใหม่ที่อยู่ที่อื่น ให้กดเพิ่ม folder แล้วเลือก folder เดิมอีกครั้ง PushAs หาลึกลงไป 4 ชั้น',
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
      id: 'orange',
      group: 'Commit ของคุณ',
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
        'กดปุ่มแก้ใน git graph ของ repo นั้น commit ที่ยังไม่ได้ push จะได้ชื่อกับอีเมลที่ถูก ส่วนอันที่ push ไปแล้วจะไม่แก้ เพราะคนอื่นอาจดึงไปแล้ว',
        'ข้อความ วันที่ และไฟล์เหมือนเดิม แต่ commit จะได้ ID ใหม่ ถ้าอยากดูของเก่า `git reflog main` ยังมีอยู่',
        'Commit นับว่าผิดเมื่ออีเมลไม่ตรงกับ account ที่ repo ใช้อยู่ตอนนี้ กด “ตรวจทุก commit” เพื่อตรวจใหม่ทั้งหมด แล้วจะถามเรื่องอีเมลที่ไม่รู้จักอีกครั้งด้วย',
      ],
    },
    {
      id: 'graph',
      name: 'Git graph',
      text: [
        'กดที่แถบจุดของ repo ในรายการ ในหน้านี้สีคือ branch แต่สีส้มยังแปลว่าผิด account เหมือนเดิม',
        'กดที่ commit เพื่อดูคำอธิบายกับไฟล์ที่แก้ กดที่ไฟล์เพื่อหาทุก commit ที่เคยแก้ไฟล์นั้น',
        'ค้นได้ทั้งข้อความ ชื่อคน branch ID ของ commit วันที่แบบ `2026-12-25` และไฟล์แบบ `App.svelte` หรือ `src/` โดยดูจาก commit ที่อ่านมาแล้ว ทีละ 3,000 อัน กด “หาใน commit ที่เก่ากว่า” เพื่อย้อนหาต่อ',
      ],
    },
    {
      id: 'email',
      group: 'เมื่อมีปัญหา',
      name: 'Key กับอีเมล',
      text: [
        'Key บอกว่าใครเป็นคน push ส่วนอีเมลบอกว่า commit เป็นของใคร การเชื่อมต่อพิสูจน์ได้แค่ key',
        'PushAs เลยถามหนึ่งครั้งว่าอีเมลนี้อยู่ใน account เดียวกับ key ไหม ถ้าไม่ใช่ git host จะไม่นับว่า commit นั้นเป็นของคุณ',
        'ใช้ key ที่มีอยู่แล้วได้ ตัวที่ gh ตั้งไว้ให้ก็ได้ แต่ account ที่สองใน git host เดียวกันต้องมี key ของตัวเอง PushAs จำแค่ว่า key อยู่ที่ไหน ไม่ได้ copy ไปเก็บ ส่วน key ที่ PushAs สร้างให้จะไม่มี passphrase อย่าส่งไฟล์นี้ให้ใคร',
      ],
    },
    {
      id: 'trouble',
      name: 'เวลาใช้ไม่ได้',
      text: [
        'ถ้า git บอกว่า `empty ident name` แปลว่า repo นั้นยังไม่มี account และคุณเปิดห้าม commit ไว้ เลือก account ให้มันก่อน',
        'ถ้า host ไม่รู้จัก key ให้ copy public key จากการ์ด account ไปใส่ใน host แล้วเช็คใหม่',
        'ถ้า key มี passphrase ให้รัน `ssh-add` ก่อน แต่ถ้า host ไม่ตอบเลย ลองดูเน็ตหรือ VPN',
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
        'ทุกอย่างอยู่ในเครื่องนี้ PushAs ไม่มี server และไม่เก็บรหัสผ่านหรือ token ตอนเช็คอัปเดตก็แค่ถาม GitHub ว่าเวอร์ชันล่าสุดคืออะไร',
        'ก่อนถอน PushAs ให้ตั้งทุก repo เป็น “ไม่มี account” และเอา folder อัตโนมัติออกก่อน เพราะถ้า folder ตั้งค่าหายไป git จะกลับไปใช้ค่ากลางของเครื่องโดยไม่เตือน',
      ],
    },
  ],
}
