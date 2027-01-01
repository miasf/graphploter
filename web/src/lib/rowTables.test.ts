// 答えの表を前の版と比べる道具（core/scripts/rows/）: 判定の段・時間切れを合格に数えないこと・表の読み漏れが無いこと
// 台本は型の検査の外（core/）なので、行き先を式で渡して読む（中身まで検査しない）
const script = (name: string) => import(new URL(`../../../core/scripts/rows/${name}`, import.meta.url).href)
const { compare, fits, parse, verdict, worse } = await script('compare.mjs')
const { make } = await script('tables.mjs')

let failures = 0
const check = (name: string, got: unknown, want: unknown) => {
  if (JSON.stringify(got) === JSON.stringify(want)) return
  failures++
  console.log(`NG  ${name}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
}
const a = (kind: string, value = '', end = '答えた') => ({ end, kind, exact: '', value, ms: 1 })
const late = a('30 秒で終わらない', '', '時間切れ')

// 段
for (const [kind, want] of [
  ['成り立つ（真）。恒等式', '真'],
  ['成り立たない（偽）。反例: n = 0 では成り立つ（真）', '偽'],
  ['陰関数（恒等式としては偽）', '偽'],
  ['a の定義（数列の点。前の行の a_n とは違う数列です（1 番は、前の行 1・この行 2））', '偽'],
  ['数値では決められません', '決められない'],
  ['陰関数', '図や値'],
]) check(kind, verdict(a(kind)), want)
check('時間切れの段', verdict(late), '時間切れ')

// 時間切れ・止まったは、どの答えとも合わない（「偽と言わないことだけを見る」行でも）
for (const want of ['真', '偽', '真?', '≠偽', '中', '無', '文円']) check(`時間切れ ${want}`, fits(want, late), false)
check('止まった', fits('真?', a('', '', '止まった')), false)
// 答えの欄の形
for (const [want, got, ok] of [
  ['真', a('成り立つ（真）'), true],
  ['真', a('決められません'), false],
  ['真?', a('決められません'), true],
  ['偽?', a('成り立つ（真）'), false],
  ['≠偽', a('成り立たない（偽）'), false],
  ['中', a('陰関数'), true],
  ['=18/67', a('数', '0.26865671641791045'), true],
  ['=18/67', a('数', '0.27'), false],
  ['=3/10', a('値 0.3（期待値）'), true],
  ['=-1/4', a('値 −0.25'), true],
  ['無', a('数', ''), true],
  ['無', a('数', '2'), false],
  ['文円', a('円の線'), true],
  ['絵', a('円の線'), undefined],
] as [string, ReturnType<typeof a>, boolean | undefined][]) check(`${want} と ${got.kind} ${got.value}`, fits(want, got), ok)

// 悪くなったか
for (const [want, old, now, ok] of [
  ['真', a('成り立つ（真）'), a('決められません'), true],
  ['真', a('決められません'), a('成り立つ（真）'), false],
  ['偽', a('成り立つ（真）'), a('成り立たない（偽）'), false],
  ['', a('成り立つ（真）'), a('成り立たない（偽）'), true],
  ['', a('陰関数'), late, true],
  ['', a('決められません'), a('陰関数'), false],
  ['真?', a('決められません'), late, true],
] as [string, ReturnType<typeof a>, ReturnType<typeof a>, boolean][]) check(`${want}: ${old.kind} → ${now.kind}`, worse(want, old, now), ok)

// 比べた結果: 流れていない行は黙って消えない
const want = new Map(['p', 'q', 'r', 's'].map((k) => [k, { at: k, want: '真', source: k }]))
const text = (rows: string[][]) => rows.map((r) => r.join('\t')).join('\n')
const yes = ['答えた', '成り立つ（真）', '', '', '3']
const now = parse(text([['p', ...yes], ['q', '時間切れ', '30 秒で終わらない', '', '', '30000'], ['r', '答えた', '成り立つ（真）。別の言い方', '', '', '2']]))
const old = parse(text(['p', 'q', 'r', 's'].map((k) => [k, ...yes])))
const c = compare(want, now, old)
check('流れていない行', c.missing.map((r: { at: string }) => r.at), ['s'])
check('変わった行', c.changed.map((r: { step: string; bad: boolean }) => [r.step, r.bad]), [['真 → 時間切れ', true]])
check('文だけ変わった行', c.texts.length, 1)
check('時間切れは合わない行に入る', [c.wrong.length, c.late.length], [1, 1])

// 表の読み漏れ: core/tests/data の行の表は全部、読み方が決まっていて、どの行も計算エンジンの文になる
const { rows, missed } = await make({})
check('読み方の決まっていない表', missed, [])
check('画面の変換で読めない行', rows.filter((r: { how: string }) => r.how === '読めない').map((r: { at: string }) => r.at), [])
check('鍵は行ごとに違う', new Set(rows.map((r: { key: string }) => r.key)).size, rows.length)
if (rows.length < 25000) check('行の数', rows.length, '25,000 以上')

if (failures > 0) throw new Error(`${failures} 個のテストが失敗`)
console.log(`rowTables.test.ts: ok（行 ${rows.length}）`)
export {}
