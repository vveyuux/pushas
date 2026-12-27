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
      id: 'auto',
      name: 'Automatic accounts',
      text: [
        'In Settings, under Automatic accounts, you give a whole folder an account. Every repo in it uses that account, also the ones you clone there later. If one folder is inside another, the closest one wins.',
        'A repo with its own account keeps it. To go back, choose Same as its folder on its tag.',
        'In the same window you can make git refuse commits in repos without an account. Git then says `empty ident name`, and choosing an account solves it.',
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
        'Each column is a day and the dots are your commits, in the color of the account. If your busiest day is too tall to fit, one dot stands for a few commits. Orange always means something is worth a look: a commit made with another of your emails, a repo without an account, or an email you have not confirmed. The opening screen counts repos without an account and commits you can still fix, press one to go straight to those repos.',
        'In the list, each repo has the same dots for its own last 30 days, up to four a day. Under the chart are the accounts with the most commits. +3 means there are three more, point at it to see them. Click a name to list only its repos and keep its dots lit. Click it again to go back. The big number counts the commits of what you are looking at: a day, an account, or all of them.',
        "Year shows one square per day, in the color of the account you used most. An orange mark means some commits that day were wrong. Click a day in either view to see its repos and commits. Teammates' commits are not counted.",
      ],
    },
    {
      id: 'graph',
      name: 'Git graph',
      text: [
        'Click a repo in a day, or its dots in the list. Here a color is a branch, not an account, but orange still means the wrong account. Small dots are merges. Click a commit for its description and files, and a file to find every commit that changed it.',
        'Search looks in messages, descriptions, people, days like `2026-12-25`, branches and commit IDs. For a file, type a name with a dot or a slash, like `App.svelte` or `src/`. Enter goes to the next match, Shift+Enter back, Esc clears.',
        'It starts with the latest 3,000 commits and reads older ones when you scroll down. A search looks through the commits it has read. Search older commits goes further back, until it finds something.',
        'Nothing in your repo changes, unless you press Fix.',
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
        "In a folder with an automatic account there's nothing to do. A new repo there uses it right away and shows up in the list by itself.",
        "Anywhere else a new repo uses this computer's default until you add it. Choose the same folder again with Add folder, and only the new ones show up.",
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
        "Choosing an account changes the commits you make from now on. To fix older ones, open the repo's git graph and press Fix. It only shows when there are commits with the wrong email that you haven't pushed.",
        "Fixing puts the right name and email on them. The message, the dates and your files stay the same, but the commits get new IDs. Commits that are already pushed stay, because teammates may have them. To go back, `git reflog main` still lists the old ones.",
        'PushAs looks through every commit you ever made once, and again when you press Check every commit, under Wrong account or on the opening screen. If it finds your name with an email it does not know, it asks if that is you. Press a number under Wrong account to see those commits in the git graph. A commit is wrong when its email is not the one of the account its repo has now, so changing the account of an old repo makes its old commits count as wrong.',
      ],
    },
    {
      id: 'trouble',
      name: "When it won't work",
      text: [
        'If git says `empty ident name`, the repo has no account and you told git to stop such commits. Choose an account for it.',
        "If the host doesn't know the key, copy the public key from the account card, add it on the host, then check again.",
        'If the key has a passphrase, run `ssh-add` first. If the host never answers, check your network or VPN. Some offices block SSH.',
      ],
    },
    {
      id: 'look',
      name: 'Look and sound',
      text: [
        'The three icons above the list change how it looks: rows, cards, or grouped by who owns the repos on the git host.',
        'Appearance in Settings has the app icon, the background, light or dark, and the language. Point at an icon or a background to try it before you choose. On the record player, press the key in the corner and the app takes on the color of the record while it plays. It goes back to your background when it stops.',
        'Sound in Settings is a wheel. Push it to the side for the volume, all the way to the left is off. Under it you choose what the keys sound like: Amp, Click or Wood.',
        'The record player, in the dock and on the opening screen, has six lo-fi records by HoliznaCC0. Press the record to play or stop it, or turn it by hand to wind the song. The records play one after the other, round and round. The button on the right repeats just one, the one on the left shuffles. The knob on the player is its volume: turn it, or press it for silence and back. Music gets quieter for a moment when a key sounds.',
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
      id: 'update',
      name: 'Updates',
      text: [
        'PushAs looks for a newer version when it opens, and every hour after that. If there is one, it tells you at the bottom right. Press Update, and it installs the new version, opens again and shows what changed. Press Later, and it waits in green at the top right until you click it.',
        "It only installs versions signed with PushAs's own key. Your accounts and repos stay as they are. The version you have is at the top right. Click it to see what changed in every version, or to check for a new one right away.",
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
      id: 'auto',
      name: 'Account อัตโนมัติ',
      text: [
        'ในตั้งค่า ตรง Account อัตโนมัติ ตั้ง account ให้ทั้ง folder ได้ ทุก repo ในนั้นจะใช้ account นั้น ตัวที่ clone มาทีหลังก็ด้วย ถ้ามี folder ซ้อนกัน จะใช้ของ folder ที่ใกล้ repo ที่สุด',
        'Repo ที่ตั้ง account เองไว้แล้วยังใช้ตัวเดิม ถ้าอยากให้กลับไปตาม folder ให้เลือก “ตาม folder” ที่ป้ายของ repo นั้น',
        'ในหน้าเดียวกัน เปิดห้าม commit ใน repo ที่ยังไม่มี account ได้ ถ้าไปเจอ git จะบอกว่า `empty ident name` เลือก account ให้ repo นั้นก็ commit ได้',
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
        'หนึ่งแถวตั้งคือหนึ่งวัน จุดคือ commit ของคุณตามสีของ account ถ้าวันที่ commit เยอะสุดสูงเกินกราฟ หนึ่งจุดจะแทนหลาย commit ส่วนสีส้มแปลว่าควรเข้าไปดูเสมอ เช่น commit ด้วยอีเมลอื่นของคุณ repo ที่ยังไม่มี account หรืออีเมลที่ยังไม่ได้ยืนยัน ใต้ปุ่มในหน้าเปิดแอปจะบอกจำนวน repo ที่ยังไม่มี account กับ commit ที่ยังแก้ได้ กดแล้วไปที่ repo พวกนั้นได้เลย',
        'ในรายการ แต่ละ repo มีจุดของตัวเองแบบเดียวกัน ย้อนหลัง 30 วัน วันละไม่เกิน 4 จุด ใต้กราฟเป็นชื่อ account ที่ commit เยอะสุด ถ้าเห็น +3 แปลว่ายังมีอีก 3 ชื่อ ชี้เพื่อดูได้ กดที่ชื่อเพื่อดูเฉพาะ repo กับจุดของ account นั้น กดซ้ำเพื่อกลับ ตัวเลขใหญ่คือจำนวน commit ของสิ่งที่กำลังดู จะเป็นวันเดียว account เดียว หรือทั้งหมดก็ได้',
        'แบบทั้งปีมีวันละช่อง ใช้สีของ account ที่ commit เยอะสุด จุดส้มที่มุมแปลว่าวันนั้นมีบาง commit ผิด account กดที่วันไหนก็ได้ทั้งสองแบบ เพื่อดูว่าทำ repo ไหน commit อะไรบ้าง ส่วน commit ของคนอื่นไม่ถูกนับ',
      ],
    },
    {
      id: 'graph',
      name: 'Git graph',
      text: [
        'เปิดได้จากชื่อ repo ในแผงของแต่ละวัน หรือกดที่แถบจุดของ repo ในรายการ ในหน้านี้สีคือ branch ไม่ใช่ account แต่สีส้มยังแปลว่าผิด account เหมือนเดิม จุดเล็กคือ merge กดที่ commit เพื่อดูคำอธิบายกับไฟล์ที่แก้ แล้วกดที่ไฟล์เพื่อหาทุก commit ที่เคยแก้ไฟล์นั้น',
        'ค้นได้จากข้อความ คำอธิบาย ชื่อคน วันที่แบบ `2026-12-25` ชื่อ branch และ ID ของ commit ถ้าจะหาไฟล์ ให้พิมพ์ชื่อที่มีจุดหรือ / เช่น `App.svelte` หรือ `src/` กด Enter ไปอันถัดไป Shift+Enter ย้อนกลับ Esc ล้างคำค้น',
        'เริ่มจาก 3,000 commit ล่าสุด พอเลื่อนลงไปก็อ่านอันเก่ากว่าต่อให้เอง ส่วนการค้นหาดูเฉพาะ commit ที่อ่านมาแล้ว กด “หาใน commit ที่เก่ากว่า” เพื่อย้อนหาต่อจนกว่าจะเจอ',
        'หน้านี้ไม่แก้อะไรใน repo ของคุณ นอกจากคุณกดปุ่มแก้เอง',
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
        'ถ้าอยู่ใน folder ที่มี account อัตโนมัติ ไม่ต้องทำอะไรเลย repo ใหม่ใช้ account นั้นทันที และขึ้นในรายการเอง',
        'ถ้าอยู่นอก folder พวกนั้น repo ใหม่จะใช้ค่ากลางของเครื่องไปก่อน จนกว่าคุณจะเพิ่มเข้ามา กดเพิ่ม folder แล้วเลือก folder เดิม จะขึ้นมาเฉพาะตัวใหม่',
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
        'การเลือก account มีผลกับ commit ใหม่เท่านั้น ถ้าจะแก้ของเก่า ให้เปิด git graph ของ repo นั้นแล้วกดปุ่มแก้ ปุ่มนี้ขึ้นเฉพาะตอนมี commit ที่อีเมลผิดและยังไม่ได้ push',
        'ชื่อกับอีเมลจะเปลี่ยนเป็นของ account ที่ถูก ส่วนข้อความ วันที่ และไฟล์เหมือนเดิม แต่ commit จะได้ ID ใหม่ อันที่ push ไปแล้วจะไม่แก้ เพราะคนอื่นอาจดึงไปแล้ว ถ้าอยากย้อนกลับ `git reflog main` ยังมี commit เก่าอยู่',
        'PushAs ตรวจทุก commit ที่คุณเคยทำให้หนึ่งครั้ง อยากตรวจใหม่ให้กด ตรวจทุก commit ในหน้าผิด account หรือหน้าเปิด ถ้าเจอชื่อคุณคู่กับอีเมลที่ไม่รู้จัก จะถามก่อนว่าใช่คุณไหม กดที่จำนวนในหน้าผิด account เพื่อดู commit พวกนั้นใน git graph ได้ ส่วน commit จะนับว่าผิดเมื่ออีเมลไม่ตรงกับ account ที่ repo ใช้อยู่ตอนนี้ ถ้าเปลี่ยน account ของ repo เก่า commit เดิมใน repo นั้นจึงนับเป็นผิดด้วย',
      ],
    },
    {
      id: 'trouble',
      name: 'เวลาใช้ไม่ได้',
      text: [
        'ถ้า git บอกว่า `empty ident name` แปลว่า repo นั้นยังไม่มี account และคุณเปิดห้าม commit ไว้ ให้เลือก account ให้มันก่อน',
        'ถ้า host ไม่รู้จัก key ให้ copy public key จากการ์ด account ไปใส่ใน host แล้วเช็คใหม่',
        'ถ้า key มี passphrase ให้รัน `ssh-add` ก่อน แต่ถ้า host ไม่ตอบเลย ลองดูเน็ตหรือ VPN บางออฟฟิศบล็อก SSH ไว้',
      ],
    },
    {
      id: 'look',
      name: 'หน้าตาและเสียง',
      text: [
        'icon 3 อันเหนือรายการใช้เปลี่ยนการจัดวาง: แบบแถว แบบการ์ด หรือจัดกลุ่มตามเจ้าของ repo บน git host',
        'ในตั้งค่า ตรง “หน้าตา” เปลี่ยน icon ของ app พื้นหลัง โหมดสว่างหรือมืด และภาษาได้ ชี้ที่ icon หรือพื้นหลังเพื่อลองดูก่อนเลือก บนเครื่องเล่นแผ่นมีปุ่มไฟตรงมุม กดเปิดแล้วตอนเพลงเล่นแอปจะเป็นสีของแผ่นนั้น พอหยุดก็กลับเป็นพื้นหลังที่ตั้งไว้',
        'ในตั้งค่า ตรง “เสียง” เป็นล้อหมุน ดันไปด้านข้างเพื่อปรับความดัง สุดทางซ้ายคือปิด ข้างใต้เลือกได้ว่าอยากให้ปุ่มมีเสียงแบบไหน: แอมป์ คลิก หรือไม้',
        'เครื่องเล่นแผ่นเสียงใน dock และหน้าเปิดแอป มีเพลงโลไฟของ HoliznaCC0 ให้เลือก 6 แผ่น กดที่แผ่นเพื่อเล่นหรือหยุด จับหมุนเพื่อกรอเพลงได้ เล่นครบทุกแผ่นแล้ววนใหม่ไปเรื่อยๆ กดปุ่มขวาเพื่อวนแผ่นเดียว ปุ่มซ้ายเพื่อสุ่มเพลง ปุ่มหมุนบนเครื่องเล่นใช้ปรับเสียงเพลง กดเพื่อปิดหรือเปิดเสียง เสียงเพลงเบาลงเองแวบหนึ่งตอนมีเสียงปุ่ม',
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
        'PushAs จะดูว่ามีเวอร์ชันใหม่ไหมตอนเปิด และทุกชั่วโมงหลังจากนั้น ถ้ามีจะบอกที่มุมขวาล่าง กดอัปเดตแล้วมันจะติดตั้ง เปิดใหม่ และขึ้นให้ดูว่ามีอะไรเปลี่ยนบ้าง ถ้ากดไว้ก่อน จะมีตัวหนังสือสีเขียวรออยู่ที่มุมขวาบน พร้อมเมื่อไรค่อยกด',
        'ติดตั้งเฉพาะเวอร์ชันที่เซ็นด้วย key ของ PushAs เท่านั้น ส่วน account กับ repo ของคุณอยู่เหมือนเดิม เวอร์ชันที่ใช้อยู่ดูได้ที่มุมขวาบน กดเพื่อดูว่าแต่ละเวอร์ชันเปลี่ยนอะไร หรือกดเช็คตัวใหม่ได้ทันที',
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
