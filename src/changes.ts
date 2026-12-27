import type { Language } from './i18n.svelte'

type Line = Record<Language, string>
export type Version = { version: string; day: string; new?: Line[]; better?: Line[]; fixed?: Line[] }

/** What changed, newest first. The first one is the version of the app, `pnpm test` checks that. */
export const changes: Version[] = [
  {
    version: '0.7.0',
    day: '2026-12-27',
    new: [
      { en: 'PushAs is a whole git app now. Click the name of a repo for everything in it: what you changed, its history, branches, remotes, tags and stashes.', th: 'PushAs ใช้ทำงานกับ git ได้ครบแล้ว กดที่ชื่อ repo แล้วเจอทุกอย่างในหน้าต่างเดียว ทั้งไฟล์ที่แก้, History, branch, remote, tag และ stash' },
      { en: 'See what you changed, stage whole files or single parts, and commit. The account the commit gets is right above the message. Discarded files go to the trash, and you can change the last commit until you push it.', th: 'ดูว่าแก้อะไรไป stage ทั้งไฟล์หรือแค่บางส่วน แล้ว commit ได้เลย account ที่จะใช้อยู่เหนือช่องข้อความ ไฟล์ที่ทิ้งไปอยู่ในถังขยะ และแก้ commit ล่าสุดได้จนกว่าจะ push' },
      { en: 'Fetch, for one repo or all of them at once. Pull and Push are buttons with the number of commits that wait.', th: 'Fetch ได้ทั้งทีละ repo และทุก repo พร้อมกัน ส่วน Pull กับ Push เป็นปุ่มที่มีเลขบอกว่ามีกี่ commit รออยู่' },
      { en: 'Make, switch, rename, merge, rebase and delete branches. If your changes are in the way, PushAs offers to stash them. A branch you deleted comes back with Undo.', th: 'สร้าง, switch, เปลี่ยนชื่อ, merge, rebase และลบ branch ได้ ถ้าที่แก้ไว้ขวางอยู่ จะมีปุ่มให้ stash ก่อน และ branch ที่ลบไปกดเอากลับมาได้' },
      { en: 'When both sides changed the same lines, you see them one above the other and choose Ours, Theirs, Both or Neither for each place. Then Continue, or Abort to go back. Pull can do this too, so nothing sends you to a terminal.', th: 'ถ้าแก้บรรทัดเดียวกันทั้งสองฝั่ง จะเห็นสองฝั่งติดกัน แล้วเลือกทีละจุดว่าจะเอา Ours, Theirs, ทั้งสอง หรือไม่เอาเลย เสร็จแล้วกดทำต่อ หรือกด Abort เพื่อย้อนกลับ ตอน pull ก็ทำแบบนี้ได้ ไม่ต้องไปแก้ใน terminal' },
      { en: 'Stash what you changed, look inside a stash, and pop, apply or drop it.', th: 'Stash ที่แก้ไว้ได้ เปิดดูข้างในได้ แล้วเลือก pop, apply หรือ drop' },
      { en: 'The git graph is called History, and does more: cherry-pick, revert, reset, a new branch or tag at any commit, and the lines that changed in every file.', th: 'Git graph ชื่อ History แล้ว และทำได้มากขึ้น ทั้ง cherry-pick, revert, reset, แตก branch หรือติด tag ที่ commit ไหนก็ได้ และดูได้ว่าแต่ละไฟล์แก้บรรทัดไหน' },
      { en: 'More git hosts: Azure DevOps, AWS CodeCommit, Hugging Face, Launchpad, SourceForge, Bitbucket Data Center, and any server of your own with its own SSH user and port. If a host only takes RSA keys, PushAs creates one.', th: 'ใช้กับ git host ได้มากขึ้น: Azure DevOps, AWS CodeCommit, Hugging Face, Launchpad, SourceForge, Bitbucket Data Center และ server ของตัวเองที่ตั้ง SSH user กับ port เองได้ ถ้า host รับเฉพาะ key แบบ RSA ก็จะสร้างแบบนั้นให้' },
    ],
    better: [
      { en: 'PushAs uses the words other git apps use: Fetch, Pull, Stage, Publish, History. Most of them are buttons with an icon now. Point at one to see its name.', th: 'ใช้คำเดียวกับโปรแกรม git อื่นแล้ว เช่น Fetch, Pull, Stage, Publish และ History ส่วนใหญ่เป็นปุ่มแบบ icon ชี้ค้างไว้จะเห็นชื่อ' },
      { en: 'With 40 repos, looking for what is new takes about a third less time. A repo with 10,000 changed files still scrolls smoothly.', th: 'มี 40 repo ก็เช็คว่ามีอะไรใหม่ได้เร็วขึ้นราวหนึ่งในสาม และ repo ที่แก้ไว้ 10,000 ไฟล์ก็ยังเลื่อนลื่น' },
      { en: 'PushAs asks which editor you use when you have more than one, and opens repos and files there. Any app will do, and you can change it in the settings.', th: 'ถ้ามี editor หลายตัว PushAs จะถามว่าใช้ตัวไหน แล้วเปิด repo กับไฟล์ในตัวนั้น เลือกแอปไหนก็ได้ และเปลี่ยนได้ในตั้งค่า' },
      { en: 'Questions before something is taken away come in a window of PushAs itself, not in one of the system.', th: 'คำถามยืนยันก่อนลบหรือเอาอะไรออก เป็นหน้าต่างของ PushAs เองแล้ว ไม่ใช่ของระบบ' },
      { en: 'How it works has five new topics, each with its own animation.', th: 'หน้าวิธีทำงานมีหัวข้อใหม่ 5 เรื่อง พร้อมภาพเคลื่อนไหวของแต่ละเรื่อง' },
    ],
    fixed: [
      { en: 'Windows and rows no longer jump when a message, a button or a number comes or goes. They slide, or keep their place.', th: 'หน้าต่างกับแถวไม่กระโดดแล้วตอนมีข้อความ ปุ่ม หรือตัวเลขเพิ่มหรือหายไป จะเลื่อนลื่นๆ หรืออยู่ที่เดิม' },
      { en: 'On a Mac, the window grows smoothly when you double-click its top. The page used to stand still until it was done.', th: 'บน Mac ดับเบิลคลิกแถบบนแล้วหน้าต่างขยายลื่นๆ เมื่อก่อนข้างในค้างจนกว่าจะขยายเสร็จ' },
      { en: 'On a card, the key to fetch slipped away from under the pointer. Every button now stays where you point, up to its edge.', th: 'ปุ่ม Fetch บนการ์ดเคยหลุดตอนชี้ เลยกดไม่ได้ ตอนนี้ทุกปุ่มกดติดจนถึงขอบ' },
      { en: 'When you look inside a folder, Add counts only the repos in there.', th: 'ตอนเปิดดูข้างใน folder ปุ่มเพิ่มนับเฉพาะ repo ใน folder นั้น' },
      { en: 'Menus are as wide as their words, and no ring around a field or button is cut off.', th: 'เมนูกว้างพอดีกับข้อความ และขอบรอบช่องหรือปุ่มที่เลือกอยู่ไม่โดนตัดแล้ว' },
      { en: 'A Bitbucket account no longer says it is not connected when it is.', th: 'Account ของ Bitbucket ไม่ขึ้นว่ายังไม่ได้เชื่อมต่อแล้ว ถ้าเชื่อมต่อไว้จริง' },
    ],
  },
  {
    version: '0.6.0',
    day: '2026-12-27',
    new: [
      { en: 'Clone a repo from GitHub or another host with the right account. Paste its link, or the whole git clone line. PushAs suggests the account and the place, and shows how far it is.', th: 'Clone repo จาก GitHub หรือ host อื่นด้วย account ที่ถูกได้เลย วางลิงก์หรือวาง git clone มาทั้งบรรทัดก็ได้ PushAs เลือก account กับที่เก็บไว้ให้ก่อน และบอกว่าไปถึงไหนแล้ว' },
      { en: 'Connect a folder to a repo that has files already. What you miss comes in, yours stays, and nothing goes up until you press Push.', th: 'ต่อ folder ในเครื่องกับ repo ที่มีไฟล์อยู่แล้วได้ ไฟล์ที่ยังไม่มีจะเข้ามา ของคุณอยู่เหมือนเดิม และยังไม่มีอะไรขึ้นไปจนกว่าจะกด Push' },
      { en: 'Push and get commits from the list. Each repo says how many are waiting, and it goes with the account of that repo. If some have the wrong account, you fix those first.', th: 'Push และรับ commit จากในรายการได้ แต่ละ repo บอกว่ารออยู่กี่อัน และใช้ account ของ repo นั้นให้เอง ถ้ามีอันที่ผิด account จะให้แก้ก่อน' },
      { en: 'Look inside folders before you add them. Open one after the other, and pick single repos or all of them. Or drag folders from your computer onto the window.', th: 'ก่อนเพิ่ม เปิดดูข้างใน folder ได้แล้ว เปิดลึกลงไปได้เรื่อยๆ เลือก repo ทีละตัวหรือเอาทั้งหมดก็ได้ จะลาก folder มาวางบนหน้าต่างเลยก็ได้' },
      { en: 'Start git in a project that has none. Choose an account, and decide if PushAs makes the first commit. Files named like passwords and keys stay out, and you see which ones first.', th: 'เริ่ม git ในโปรเจกต์ที่ยังไม่มีได้ เลือก account แล้วเลือกว่าจะให้ทำ commit แรกด้วยไหม ไฟล์ที่ชื่อเหมือนรหัสผ่านหรือ key จะไม่ถูกเอาเข้าไป และบอกก่อนว่ามีไฟล์ไหนบ้าง' },
      { en: 'Put a project on GitHub or another host for the first time. PushAs opens the page to make the repo, sets the remote, makes the first commit if there is none, and pushes.', th: 'เอาโปรเจกต์ขึ้น GitHub หรือ host อื่นครั้งแรกได้จากในแอป PushAs เปิดหน้าสร้าง repo ให้ ตั้ง remote ให้ ถ้ายังไม่มี commit ก็ทำอันแรกให้ แล้ว push ให้เลย' },
      { en: 'Move or rename a repo, a folder with an automatic account, or an SSH key, and PushAs finds it again by itself. What it can not find is counted at the top, with one window to put it right. A drive that is not connected is not called gone.', th: 'ย้ายหรือเปลี่ยนชื่อ repo, folder อัตโนมัติ หรือ SSH key แล้ว PushAs ตามเจอเอง อะไรที่หาไม่เจอจะบอกจำนวนไว้ด้านบน และแก้ได้ในหน้าต่างเดียว ส่วน drive ที่ถอดอยู่ก็ไม่นับว่าหาย' },
      { en: 'Removing a repo lets you choose: only off the list, its git too, or the whole folder. The last two ask again, tell you what is pushed nowhere, and go to the trash.', th: 'ตอนเอา repo ออก เลือกได้ว่าจะเอาออกจากรายการอย่างเดียว เอา git ออกด้วย หรือลบทั้ง folder สองอย่างหลังจะถามอีกครั้ง บอกว่ามีอะไรยังไม่ได้ push และย้ายไปถังขยะ' },
    ],
    better: [
      { en: 'When something is in the way, there is a button for it right there: a remote over HTTPS, settings of the repo itself, an account for another host, a folder git does not trust, or another account of yours that can push.', th: 'ถ้ามีอะไรขวางอยู่ จะมีปุ่มแก้ให้ตรงนั้นเลย ไม่ว่าจะเป็น remote แบบ HTTPS, repo ที่ตั้งค่าของตัวเองไว้, host ที่ยังไม่มี account, folder ที่ git ไม่ไว้ใจ หรือ account อื่นของคุณที่ push ได้' },
      { en: 'After you add a key on your host, come back and PushAs checks it by itself. If a network blocks SSH, it goes through port 443 on GitHub, GitLab and Bitbucket.', th: 'ใส่ key ใน host แล้วกลับมาที่แอป PushAs จะเช็คให้เอง ถ้าเน็ตปิด SSH ไว้ จะเปลี่ยนไปใช้ port 443 ให้ใน GitHub, GitLab และ Bitbucket' },
      { en: 'Fix works in a clone without its older commits too. PushAs can get them first.', th: 'clone ที่ไม่มี commit เก่าๆ ก็แก้ได้แล้ว PushAs ไปเอา commit เก่ามาให้ก่อนได้' },
      { en: 'Every account name is in dots at the top, not only the short ones.', th: 'ชื่อ account ด้านบนเป็นตัวหนังสือจุดทุกชื่อแล้ว ไม่ใช่แค่ชื่อสั้นๆ' },
      { en: 'In a narrow window, what a repo has to say gets the whole width.', th: 'หน้าต่างแคบๆ ข้อความใต้ชื่อ repo ใช้ที่เต็มความกว้างแล้ว' },
      { en: 'If the settings files of PushAs disappear, it writes them again instead of letting git use the wrong account.', th: 'ถ้าไฟล์ตั้งค่าของ PushAs หายไป จะสร้างกลับมาให้เอง git จะได้ไม่ไปใช้ผิด account' },
    ],
    fixed: [
      { en: 'A repo on a host like gitlab.company.com was taken for one on gitlab.com, so nothing warned you about the wrong account.', th: 'Repo บน host อย่าง gitlab.company.com เคยถูกนับเป็น gitlab.com เลยไม่มีอะไรเตือนว่าผิด account' },
    ],
  },
  {
    version: '0.5.4',
    day: '2026-12-27',
    new: [
      { en: 'New commits show up by themselves. Commit or push in your editor or terminal, and about a second later the chart, the list and an open git graph have it.', th: 'commit ใหม่ขึ้นเองแล้ว commit หรือ push จาก editor หรือ terminal แล้วราวหนึ่งวินาที กราฟ รายการ และ git graph ที่เปิดอยู่ก็อัปเดตตาม' },
      { en: 'How it works is new: every topic has a small animation, the text is shorter, and the topics are in four groups. Press a command to copy it, or go straight to the page it is about. The examples are made up, so nothing of yours is on screen.', th: 'หน้าวิธีทำงานทำใหม่ ทุกหัวข้อมีภาพเคลื่อนไหวเล็กๆ ข้อความสั้นลง และแบ่งเป็น 4 กลุ่ม กดที่คำสั่งเพื่อ copy หรือกดปุ่มไปหน้าที่พูดถึงได้เลย ตัวอย่างในนั้นเป็นข้อมูลสมมติ ไม่มีข้อมูลของคุณขึ้นจอ' },
      { en: 'Go back in time under the chart. The arrows go 30 days or a year further, down to your very first commit. Press the dates between them to come back to today.', th: 'ย้อนเวลาใต้กราฟได้แล้ว กดลูกศรเพื่อถอยไปทีละ 30 วันหรือทีละปี จนถึง commit แรกของคุณ กดช่วงวันที่ตรงกลางเพื่อกลับมาวันนี้' },
    ],
    better: [
      { en: 'The name of the app, Repos and short account names are in dots now, like the opening screen. A small screen next to them counts the repos in the list.', th: 'ชื่อแอป หัวข้อ Repo และชื่อ account สั้นๆ เป็นตัวหนังสือจุดแล้ว เข้าชุดกับหน้าเปิดแอป และมีจอเล็กข้างๆ บอกว่าในรายการมีกี่ repo' },
      { en: 'Storage measures big projects much faster, about six times on a Mac.', th: 'หน้าพื้นที่วัดโปรเจกต์ใหญ่เร็วขึ้นมาก บน Mac ราว 6 เท่า' },
      { en: 'PushAs only reads the history of repos that changed, and draws nothing again when nothing did. Coming back to it is much faster.', th: 'PushAs อ่านประวัติเฉพาะ repo ที่มีอะไรเปลี่ยน ถ้าไม่มีก็ไม่วาดอะไรใหม่ กลับมาที่แอปแล้วจึงไวขึ้นมาก' },
      { en: 'Point at a name under the chart, and its commits light up from left to right.', th: 'ชี้ที่ชื่อใต้กราฟแล้ว commit ของชื่อนั้นจะสว่างไล่จากซ้ายไปขวา' },
      { en: 'PushAs asks first before it gives many repos an account at once, and before a new check forgets your answers about emails.', th: 'ถามก่อนเมื่อตั้ง account ทีละหลาย repo และก่อนตรวจใหม่ที่จะลืมคำตอบเรื่องอีเมล' },
    ],
    fixed: [
      { en: 'In Storage, moving the pointer from one project to the next no longer leaves a ghost of its papers on the folder.', th: 'หน้าพื้นที่ เลื่อนชี้จากโปรเจกต์หนึ่งไปอีกโปรเจกต์แล้ว ไม่มีเงากระดาษค้างซ้อนบน folder แล้ว' },
      { en: 'In Automatic accounts, a folder slides in without a scroll bar that blinks, and stays in its place when you choose its account.', th: 'หน้า Account อัตโนมัติ folder ใหม่เลื่อนเข้ามาลื่นๆ ไม่มี scrollbar กระพริบ และอยู่ที่เดิมตอนเลือก account' },
      { en: 'A folder there without an account can be removed now.', th: 'folder ที่ยังไม่ได้เลือก account กดเอาออกได้แล้ว' },
    ],
  },
  {
    version: '0.5.3',
    day: '2026-12-27',
    new: [{ en: 'The menu bar of a Mac shows the version, and can check for updates.', th: 'แถบเมนูบน Mac บอกเลขเวอร์ชัน และกดเช็คอัปเดตได้' }],
    better: [{ en: 'Long repo names no longer make that menu wider.', th: 'ชื่อ repo ยาวๆ ไม่ทำให้เมนูนั้นกว้างขึ้นแล้ว' }],
    fixed: [{ en: 'Wrong account said how many commits are already pushed, but not which. Press the number and the git graph opens at the first of them, however old.', th: 'หน้าผิด account บอกแค่ว่า push ไปแล้วกี่อัน แต่ไม่บอกว่าอันไหน ตอนนี้กดที่จำนวนแล้ว git graph จะเปิดที่ commit ผิดอันแรกเลย ไม่ว่าเก่าแค่ไหน' }],
  },
  {
    version: '0.5.2',
    day: '2026-12-27',
    new: [
      { en: 'PushAs looks through every commit you ever made, not just the last month, and tells you how many have the wrong account. It says how many you can still fix, and how many are already pushed.', th: 'PushAs ตรวจทุก commit ที่คุณเคยทำ ไม่ใช่แค่เดือนล่าสุด แล้วบอกว่าผิด account กี่อัน ยังแก้ได้กี่อัน และ push ไปแล้วกี่อัน' },
      { en: 'If it finds your name with an email it does not know, like an old one, it asks if that is you.', th: 'ถ้าเจอชื่อคุณคู่กับอีเมลที่ไม่รู้จัก เช่น อีเมลเก่า จะถามก่อนว่าใช่คุณไหม' },
      { en: '“Check every commit”, under Wrong account or on the opening screen, does it again, and lets you change your answers.', th: 'กด “ตรวจทุก commit” ในหน้าผิด account หรือหน้าเปิดเพื่อตรวจใหม่ หรือเปลี่ยนคำตอบเดิม' },
      { en: 'On a Mac, PushAs is in the menu bar. A dot turns orange while a wrong commit can still be fixed, and you can change the account of a repo right there. It has the buttons of the record player too. It stays when you close the window, and so does the music. Turn it off in Appearance.', th: 'บน Mac มี PushAs อยู่บนแถบเมนู จุดเป็นสีส้มเมื่อมี commit ผิดที่ยังแก้ได้ และเปลี่ยน account ของ repo จากตรงนั้นได้เลย มีปุ่มคุมเพลงด้วย ปิดหน้าต่างแล้วก็ยังอยู่ เพลงก็เล่นต่อ ปิดได้ในหน้าตา' },
    ],
    better: [
      { en: 'Wrong account lists every repo with a wrong commit, however old, with how many can be fixed. Press that number to open the git graph.', th: 'หน้าผิด account โชว์ทุก repo ที่มี commit ผิด ไม่ว่าเก่าแค่ไหน พร้อมจำนวนที่แก้ได้ กดที่จำนวนเพื่อเปิด git graph' },
      { en: '“Change app color with each song” is now a key on the record player. It lights up in the color of the record.', th: '“เปลี่ยนสีแอปตามเพลง” ย้ายไปเป็นปุ่มไฟบนเครื่องเล่นแผ่น กดแล้วไฟติดเป็นสีของแผ่น' },
      { en: 'The opening screen only counts wrong commits you can still fix.', th: 'หน้าเปิดแอปนับเฉพาะ commit ผิดที่ยังแก้ได้' },
    ],
    fixed: [{ en: "The window couldn't be moved while a dialog was open. Now drag the dark around it.", th: 'ลากหน้าต่างไม่ได้ตอนมีกล่องเปิดอยู่ ตอนนี้จับพื้นที่มืดรอบกล่องแล้วลากได้เลย' }],
  },
  {
    version: '0.5.1',
    day: '2026-12-26',
    new: [
      { en: 'Three layouts for your repos: rows, cards, or grouped by owner. Switch with the icons above the list.', th: 'รายการ repo จัดวางได้ 3 แบบ: แถว การ์ด หรือจัดกลุ่มตามเจ้าของ สลับได้ที่ icon เหนือรายการ' },
      { en: 'Every repo shows its own commits of the last 30 days. Press the dots to open its git graph.', th: 'แต่ละ repo โชว์จุด commit ของตัวเองย้อนหลัง 30 วัน กดที่จุดเพื่อเปิด git graph' },
      { en: 'Click a name under the chart to see only its repos and dots. Wrong account works too.', th: 'กดชื่อใต้กราฟเพื่อดูเฉพาะ repo กับจุดของ account นั้น กดที่ผิด account ก็ได้' },
      { en: 'A record player with six lo-fi records, in the dock and on the opening screen. Press a record to play or stop it, or turn it to wind the song. Play them all round and round, repeat one, or shuffle. A knob on the player is its volume, press it for silence.', th: 'มีเครื่องเล่นแผ่นเสียงพร้อมเพลงโลไฟ 6 แผ่น ทั้งใน dock และหน้าเปิดแอป กดที่แผ่นเพื่อเล่นหรือหยุด จับหมุนเพื่อกรอเพลงได้ วนทุกแผ่น วนแผ่นเดียว หรือสุ่มก็ได้ มีปุ่มหมุนปรับเสียงบนเครื่องเล่น กดเพื่อปิดเสียง' },
      { en: '“Change app color with each song” is a switch on the Music page and in Appearance. While a record plays, the app slowly takes on its color, and goes back to your background when it stops.', th: 'เปิด “เปลี่ยนสีแอปตามเพลง” ได้ในหน้าเพลงและหน้าตา ตอนเพลงเล่นแอปจะค่อยๆ เปลี่ยนเป็นสีของแผ่นนั้น พอหยุดก็กลับเป็นพื้นหลังที่ตั้งไว้' },
      { en: 'The opening screen says if every repo is in order. If not, press what it says to go straight to those repos.', th: 'หน้าเปิดแอปบอกเลยว่าทุก repo เรียบร้อยดีไหม ถ้ามีอะไรค้าง กดแล้วไปที่ repo พวกนั้นได้ทันที' },
    ],
    better: [
      { en: 'The big number by the chart counts the commits of what you look at: a day, an account, or everything. The chart has dates now, and no reflections that look like commits.', th: 'ตัวเลขใหญ่ข้างกราฟนับ commit ของสิ่งที่กำลังดู: วัน account หรือทั้งหมด กราฟมีวันที่กำกับแล้ว และไม่มีเงาสะท้อนที่ดูเหมือน commit' },
      { en: 'In the git graph, the description and files slide open faster, and the list stays still while they do.', th: 'ใน git graph คำอธิบายกับไฟล์เปิดปิดเร็วขึ้น และรายการไม่ขยับตามระหว่างเปิด' },
      { en: 'The commits of a day no longer flash a scroll bar as you go from day to day.', th: 'กดเปลี่ยนวันไปเรื่อยๆ แถบเลื่อนไม่โผล่แวบแล้ว' },
      { en: 'Light mode is easier to read: darker small text and icons, clearer edges, and a brighter chart.', th: 'โหมดสว่างอ่านง่ายขึ้น ตัวหนังสือเล็กกับ icon เข้มขึ้น ขอบปุ่มชัดขึ้น กราฟสว่างขึ้น' },
      { en: 'With many accounts, their names under the chart stay on one line. The rest are behind a +.', th: 'มีหลาย account ชื่อใต้กราฟก็อยู่บรรทัดเดียว ที่เหลือรวมไว้ในปุ่ม +' },
      { en: 'In Appearance, the theme is three icons: a screen to match your computer, a sun and a moon.', th: 'ในหน้าตา ธีมเป็นรูป 3 อัน: จอคือตามเครื่อง ดวงอาทิตย์คือสว่าง ดวงจันทร์คือมืด' },
      { en: 'The version in the corner is on a small lit screen. Press it to see what changed.', th: 'เลขเวอร์ชันที่มุมจออยู่บนจอไฟเล็กๆ กดเพื่อดูว่ามีอะไรเปลี่ยน' },
    ],
  },
  {
    version: '0.5.0',
    day: '2026-12-26',
    new: [
      { en: 'A new look: keys you press, a wheel for the volume, and lit screens. The logo is new too.', th: 'หน้าตาใหม่ มีปุ่มที่กดแล้วยุบ ล้อหมุนปรับเสียง และจอมีไฟ logo ก็เปลี่ยนใหม่ด้วย' },
      { en: 'Three sound styles: Amp, Click and Wood. Pick one under the volume wheel.', th: 'เสียงมีให้เลือก 3 แบบ: Amp, Click และ Wood เลือกได้ใต้ล้อปรับเสียง' },
      { en: 'A soft tick as you scroll past a day in the git graph, or a version here.', th: 'เลื่อนผ่านวันใน git graph หรือเลื่อนผ่านเวอร์ชันในหน้านี้ จะมีเสียงติ๊กเบาๆ' },
    ],
    better: [
      { en: 'On a Mac, the page glides when you turn a mouse wheel.', th: 'บน Mac หมุนล้อเมาส์แล้วหน้าเลื่อนนุ่มขึ้น ไม่กระโดด' },
      { en: 'Check a few accounts at once. Each one gets its own answer, with its name.', th: 'เช็กการเชื่อมต่อหลาย account พร้อมกันได้ แต่ละอันมีคำตอบของตัวเองพร้อมชื่อ' },
      { en: 'How it works uses far less power while it is open.', th: 'หน้าวิธีทำงานกินเครื่องน้อยลงมากตอนเปิดค้างไว้' },
    ],
    fixed: [
      { en: 'Account cards ran into the search field when you scrolled.', th: 'เลื่อนแล้วการ์ด account ไปชนช่องค้นหา' },
      { en: 'Some icons sat a pixel off the middle of their button.', th: 'icon บางอันเยื้องจากกลางปุ่มไปนิดหนึ่ง' },
    ],
  },
  {
    version: '0.4.1',
    day: '2026-12-26',
    new: [
      { en: 'On a Mac, the icon you choose stays in the Dock when PushAs is closed. If PushAs was in your Dock before this version, do this once: take it out of the Dock, quit PushAs, open it again, then keep it in the Dock.', th: 'บน Mac ปิด PushAs แล้ว icon ที่เลือกไว้ยังอยู่ใน Dock ถ้าปัก PushAs ไว้ก่อนเวอร์ชันนี้ ให้ทำครั้งเดียว: เอาออกจาก Dock ปิด PushAs เปิดใหม่ แล้วปักอีกที' },
    ],
    better: [{ en: 'On the opening screen, the ring of dots opens into a flower with Appearance. Press it again to close.', th: 'ที่หน้าเปิด กดวงจุดแล้วบานเป็นดอกไม้พร้อมเปิดหน้าตา กดซ้ำเพื่อปิดได้' }],
  },
  {
    version: '0.4.0',
    day: '2026-12-26',
    new: [
      { en: 'The first time you open PushAs, it takes you through the setup: account, connection, folder, and an account for each repo.', th: 'เปิด PushAs ครั้งแรก จะพาตั้งค่าทีละขั้น: เพิ่ม account, เชื่อมต่อ, เพิ่ม folder แล้วเลือก account ให้แต่ละ repo' },
      { en: 'Appearance, with the language, opens from the opening screen too.', th: 'เปิดหน้าตาได้ตั้งแต่หน้าเปิด เลือกภาษาในนั้นได้เลย' },
      { en: 'A volume knob for the sounds, under Settings.', th: 'ปรับระดับเสียงได้ด้วยลูกบิด อยู่ในเมนูตั้งค่า' },
    ],
    fixed: [{ en: 'PushAs could freeze on its opening screen when macOS asked for folder access.', th: 'PushAs ค้างที่หน้าเปิดได้ ถ้า macOS ถามเรื่องสิทธิ์เข้าถึง folder ตอนนั้นพอดี' }],
  },
  {
    version: '0.3.1',
    day: '2026-12-26',
    better: [
      { en: 'PushAs looks for updates every hour, not only when it opens.', th: 'PushAs เช็คอัปเดตทุกชั่วโมง ไม่ใช่แค่ตอนเปิด' },
      { en: 'A nicer window when you install it on a Mac.', th: 'หน้าต่างติดตั้งบน Mac สวยขึ้น' },
    ],
    fixed: [
      { en: 'After an update, the Mac Dock showed PushAs twice. From the next update on it stays one icon.', th: 'อัปเดตแล้วมี PushAs สอง icon ใน Dock ของ Mac ตั้งแต่อัปเดตครั้งหน้าจะเหลืออันเดียว' },
      { en: 'The settings button now turns smoothly into a cross.', th: 'ปุ่มตั้งค่าเปลี่ยนเป็นกากบาทแบบลื่นๆ แล้ว' },
      { en: 'A second date showed under the one at the top of the git graph.', th: 'วันที่ด้านบนของ git graph มีอีกอันซ้อนอยู่ข้างใต้' },
    ],
  },
  {
    version: '0.3.0',
    day: '2026-12-26',
    new: [{ en: 'Check for updates whenever you like, in this window.', th: 'เช็คอัปเดตเองได้ทุกเมื่อในหน้านี้' }],
    better: [
      { en: 'The git graph goes back to the first commit. Scroll down and it reads older ones.', th: 'Git graph ย้อนได้ถึง commit แรก เลื่อนลงไปแล้วอ่านอันเก่ากว่าต่อให้เอง' },
      { en: 'Search in the git graph can look through older commits too.', th: 'ค้นหาใน git graph ย้อนไปหาใน commit ที่เก่ากว่าได้' },
    ],
    fixed: [
      { en: 'The arrow keys in the git graph stopped working after a click and some scrolling.', th: 'คลิกที่ commit ใน git graph แล้วกดลูกศรไปสักพัก ลูกศรจะใช้ไม่ได้' },
    ],
  },
  {
    version: '0.2.0',
    day: '2026-12-26',
    new: [
      { en: 'Give a whole folder an account. Repos you clone there later use it too.', th: 'ตั้ง account ให้ทั้ง folder ได้ repo ที่ clone มาทีหลังก็ใช้ด้วย' },
      { en: "Fix commits made with the wrong account, as long as they aren't pushed.", th: 'แก้ commit ที่ผิด account ได้ ถ้ายังไม่ได้ push' },
      { en: 'Let git refuse commits in repos without an account.', th: 'สั่งให้ git ไม่ยอม commit ใน repo ที่ยังไม่มี account ได้' },
      { en: 'Click a day to see its repos and commits, or look at a whole year.', th: 'กดที่วันไหนก็ได้เพื่อดู repo กับ commit ของวันนั้น หรือดูทั้งปีก็ได้' },
      { en: 'A git graph for every repo, with search and the files each commit changed.', th: 'Git graph ของทุก repo ค้นหาได้ และดูได้ว่าแต่ละ commit แก้ไฟล์ไหน' },
      { en: "PushAs tells you when there's a new version and installs it for you.", th: 'มีเวอร์ชันใหม่เมื่อไร PushAs จะบอกและติดตั้งให้' },
      { en: 'Rose, a pink background and app icon.', th: 'พื้นหลังกับ icon สีชมพู Rose' },
    ],
    better: [
      { en: 'One Settings button in the dock instead of five.', th: 'รวม 5 ปุ่มใน dock เป็นปุ่มตั้งค่าปุ่มเดียว' },
      { en: 'Ready to use in about half the time.', th: 'เปิดมาใช้ได้เร็วขึ้นราวเท่าตัว' },
      { en: 'Buttons and fields are easier to see in the light theme.', th: 'ปุ่มกับช่องกรอกในธีมสว่างเห็นชัดขึ้น' },
      { en: 'New scroll bars. When you search a git graph, a yellow strip shows where the matches are.', th: 'Scroll bar แบบใหม่ และตอนค้นหาใน git graph มีแถบเหลืองบอกว่าเจอตรงไหนบ้าง' },
      { en: 'The Linux package installs git and ssh if they are missing.', th: 'ตัวติดตั้งบน Linux ลง git กับ ssh ให้ ถ้ายังไม่มี' },
    ],
    fixed: [
      { en: 'The dots could stop moving on Windows.', th: 'จุดบน Windows บางทีหยุดขยับไปเลย' },
      { en: 'Every word on the opening screen now stays equally long.', th: 'คำบนหน้าเปิดอยู่นานเท่ากันทุกคำแล้ว' },
    ],
  },
  {
    version: '0.1.0',
    day: '2026-12-26',
    new: [
      { en: 'Every repo gets its own account: the name and email on commits, and the SSH key for pushes.', th: 'แต่ละ repo มี account ของตัวเอง ทั้งชื่อกับอีเมลบน commit และ SSH key ที่ใช้ push' },
      { en: 'Runs on macOS, Windows and Linux, in English and Thai.', th: 'ใช้ได้บน macOS, Windows และ Linux มีทั้งภาษาอังกฤษและไทย' },
    ],
  },
]
