import type { Language } from './i18n.svelte'

type Line = Record<Language, string>
export type Version = { version: string; day: string; new?: Line[]; better?: Line[]; fixed?: Line[] }

/** What changed, newest first. The first one is the version of the app, `pnpm test` checks that. */
export const changes: Version[] = [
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
