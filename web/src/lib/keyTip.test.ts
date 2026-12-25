import { placeTip, shortTip, type Box } from './keyTip.ts'

const failures: string[] = []
const eq = (what: string, a: unknown, b: unknown) => {
  if (JSON.stringify(a) !== JSON.stringify(b)) failures.push(`${what}: ${JSON.stringify(a)} → ${JSON.stringify(b)}`)
}

eq('一覧を省く', shortTip('座標についての線積分（向きに依る）。長押しで、微分形式・縁'), '座標についての線積分（向きに依る）')
eq('括弧の中', shortTip('掛け算（長押しで外積・直積）'), '掛け算')
eq('括弧の途中', shortTip('外積 a ∧ b（ベクトルどうし。長押しで、体積（3 本）・次元）'), '外積 a ∧ b（ベクトルどうし）')
eq('一覧の無い名前', shortTip('等しくない \\ne'), '等しくない \\ne')
eq('一覧だけの名前は、そのまま', shortTip('長押しで 2〜9'), '長押しで 2〜9')

const box = (left: number, top: number, w: number, h: number): Box => ({ left, top, right: left + w, bottom: top + h })
const over = (a: Box, b: Box) => a.left < b.right && b.left < a.right && a.top < b.bottom && b.top < a.bottom

// どの大きさでも、出すなら候補の欄に重ならず画面の中
let shown = 0
let none = 0
for (const [vw, vh] of [[360, 740], [390, 844], [844, 390], [1300, 860]]) {
  const view = { width: vw, height: vh }
  for (const pw of [120, 346, 600]) for (const ph of [60, 200, 450]) for (const kx of [4, vw / 2, vw - 64]) for (const ky of [vh - 330, vh - 150, vh - 60]) {
    if (pw > vw || ky - ph < -200) continue
    const key = box(kx, ky, 60, 40)
    const panel = box(Math.max(0, Math.min(kx + 30 - pw / 2, vw - pw)), ky - ph + 5, pw, ph)
    for (const [w, h] of [[80, 32], [245, 330], [280, 90]]) {
      const at = placeTip(w, h, key, panel, view)
      if (!at) { none++; continue }
      shown++
      const b = box(at.left, at.top, w, h)
      if (over(b, panel)) failures.push(`候補に重なる: 画面 ${vw}×${vh}・欄 ${pw}×${ph}・吹き出し ${w}×${h}`)
      if (b.left < 0 || b.top < 0 || b.right > vw || b.bottom > vh) failures.push(`画面の外: ${vw}×${vh}・${JSON.stringify(b)}`)
    }
  }
}
if (!shown || !none) failures.push(`置ける例・置けない例の両方が要る: ${shown}・${none}`)
// 欄が画面の上まで届くときは、キーの下
eq('キーの下', placeTip(280, 90, box(294, 530, 60, 40), box(7, 8, 346, 540), { width: 360, height: 740 }), { left: 76, top: 576 })
// 欄が無ければ、今までどおりキーの上
eq('キーの上', placeTip(100, 30, box(10, 600, 60, 40), null, { width: 360, height: 740 }), { left: 4, top: 564 })

if (failures.length) { console.error(failures.join('\n')); throw new Error(`keyTip: ${failures.length} 件失敗`) }
console.log(`keyTip: ok（置けた ${shown}・出さない ${none}）`)
