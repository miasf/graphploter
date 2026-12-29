// rowLook.ts のテスト: 式の下のボタンで出した見た目が、保存・共有リンク・元に戻すで戻る。実行: npm test
// @ts-expect-error 画面の tsconfig には node の型が無い（テストは node で流す）
import { readdirSync, readFileSync } from 'node:fs'
import { flatten, History, type Snap } from './history.ts'
import { decodeState, encodeState, isState, type SavedItem, type SavedState } from './persist.ts'
import { lookIsStep, PLAYED_LOOKS, restoredDefinition, restoredLooks, ROW_LOOKS, savedDefinition, savedLooks, type RowLooks } from './rowLook.ts'
import type { PlotItem } from './types.ts'

let failed = 0
function check(what: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) !== JSON.stringify(want)) {
    failed++
    console.error(`✗ ${what}: ${JSON.stringify(got)}（${JSON.stringify(want)} のはず）`)
  }
}

/** どの鍵も 1 つずつ: 選んだ値の見本（鍵を足したら、ここにも足す） */
const CHOSEN: RowLooks = {
  lift: 0.25,
  unroll: 0.5,
  flatten: 0,
  surface: 0.4,
  storySpeed: 2,
  upperEnd: -1.5,
  frame: 7,
  chord: true,
  'lesson.open': true,
  'lesson.eps': 0.02,
  'lesson.delta': 0.125,
  'lesson.index': 40,
  'lesson.value': -3,
  'multi.radial': true,
  'multi.paths': true,
  'table.page': 2,
  digits: 2,
  'exact.digits': 1,
  'exact.more': true,
  'logic.tab': 'kmap',
  'logic.kind': 'nand',
  'logic.circuit': false,
  'logic.zeros': true,
  'fsm.tab': 'design',
  'fsm.minimized': false,
  'fsm.flipflop': 'JK',
  'fsm.gray': true,
  'outputs.circuit': false,
  'elimination.all': true,
}
check('見本は、表の鍵の全部', Object.keys(CHOSEN).sort(), Object.keys(ROW_LOOKS).sort())
const item = (looks: RowLooks) => restoredLooks(looks) as PlotItem
for (const [key, v] of Object.entries(CHOSEN)) check(`${key} が往復する`, savedLooks(item({ [key]: v })), { [key]: v })
check('全部いっしょでも往復する', savedLooks(item(CHOSEN)), CHOSEN)

// ---- 既定・古い保存データ・壊れた値 ----
const blank = restoredLooks(undefined)
check('古い保存データ（looks が無い）は、何も選んでいない', [Object.values(blank).every((v) => v === undefined), savedLooks(blank)], [true, undefined])
check('既定のままなら書かない', savedLooks({ ...blank, integralLift: 1, integralUnroll: 0, looks: { 'lesson.eps': 0.1, 'lesson.open': false } }), undefined)
for (const bad of [null, 3, 'x', [1, 2], { lift: 'a' }, { lift: 2 }, { frame: 1.5 }, { frame: -1 }, { 'lesson.eps': 0 }, { 'logic.tab': '<b>' }, { digits: 9 }, { unknown: 1 }, { upperEnd: null }, { constructor: 1 }])
  check(`使えない値は捨てる: ${JSON.stringify(bad)}`, savedLooks(restoredLooks(bad)), undefined)
check('使えない値の隣は残す', savedLooks(restoredLooks({ lift: 5, frame: 3 })), { frame: 3 })
check('戻すときは、無い項目も消す（前の値が残らない）', Object.keys(restoredLooks({ lift: 0.5 })).includes('viewFrame'), true)

// ---- 共有リンク・ファイルの形 ----
const row = (latex: string, more: Partial<SavedItem> = {}): SavedItem => ({ latex, color: '#c74440', visible: true, opacity: 1, ...more }) as SavedItem
const state = (items: SavedItem[]): SavedState =>
  ({ version: 1, items, domain: { xmin: -3, xmax: 3, ymin: -3, ymax: 3, zmin: -3, zmax: 3 }, resolution: 40, implicitResolution: 40, perspective: 50, dark: false, space: { dims: 3, axes: [0, 1, 2] } }) as unknown as SavedState
{
  const back = await decodeState(await encodeState(state([row('y=x', { looks: CHOSEN, view: { paths: '(t,0);;(t,t)' } })])))
  check('共有リンクが読める', isState(back), true)
  const it = (back as SavedState).items[0]
  check('共有リンクで戻る', [savedLooks(restoredLooks(it.looks)), it.view], [CHOSEN, { paths: '(t,0);;(t,t)' }])
}

// ---- 元に戻す ----
const flat = (looks?: RowLooks) => flatten({ state: state([row('y=x', looks ? { looks } : {})]), ids: [4] } as Snap)
for (const [key, v] of Object.entries(CHOSEN)) {
  const h = new History(flat())
  check(`${key}: 段になるか`, h.commit(flat({ [key]: v })), lookIsStep(key))
  if (lookIsStep(key)) check(`${key}: 戻すと消える`, h.travel('undo')!.target, flat())
}
{
  const gone = flatten({ state: state([]), ids: [] } as Snap)
  const h = new History(flat(CHOSEN))
  h.commit(gone)
  check('行を消して戻すと、見た目も全部戻る', h.travel('undo')!.target, flat(CHOSEN))
  for (const key of Object.values(PLAYED_LOOKS)) check(`▶ で動く ${key} は表にある`, key in ROW_LOOKS && lookIsStep(key), true)
}

// ---- 「定義を開く」 ----
{
  const opened = { before: 'A', after: 'B ', rows: [{ id: 11, latex: 'f(x)=x' }, { id: 12, latex: 'f(x)=x' }, { id: 13, latex: 'gone' }], note: '注' }
  const saved = savedDefinition({ definition: opened, latex: 'B' })
  check('今の式と、足した行の式で持つ', saved, { before: 'A', after: 'B', rows: ['f(x)=x', 'f(x)=x', 'gone'], note: '注' })
  const rows = [{ id: 1, latex: 'f(x)=x' }, { id: 2, latex: 'B' }, { id: 3, latex: 'f(x)=x' }, { id: 4, latex: 'y=1' }, { id: 5, latex: 'f(x)=x' }]
  const back = restoredDefinition(saved, rows[1], rows)
  check('下の行だけを、1 つずつ取る（消した行は無し）', back, { before: 'A', after: 'B', rows: [{ id: 3, latex: 'f(x)=x' }, { id: 5, latex: 'f(x)=x' }], note: '注' })
  check('式が違えば、戻すボタンは出さない', restoredDefinition(saved, rows[3], rows), undefined)
  check('開けなかった注は保存しない', savedDefinition({ definition: { note: '開けません' }, latex: 'B' }), undefined)
  for (const bad of [undefined, null, 'x', {}, { ...saved, rows: 3 }, { ...saved, rows: [1] }, { ...saved, before: 2 }]) check(`壊れた形は捨てる: ${JSON.stringify(bad)}`, restoredDefinition(bad, rows[1], rows), undefined)
}

// ---- 部品が使う鍵は、必ず表にある（表に無い鍵は保存されない） ----
{
  const here = new URL('./', import.meta.url)
  const files = ['', 'views/'].flatMap((d) => readdirSync(new URL(d, here)).filter((f: string) => f.endsWith('.svelte')).map((f: string) => d + f))
  const used = files.flatMap((f) => [...readFileSync(new URL(f, here), 'utf8').matchAll(/keptLook(?:<[^(]*>)?\('([^']+)'/g)].map((m) => m[1]))
  check('鍵を使う部品がある', used.length > 15, true)
  for (const key of used) check(`${key} は表にある`, key in ROW_LOOKS && !ROW_LOOKS[key].field, true)
  for (const [key, look] of Object.entries(ROW_LOOKS)) if (!look.field) check(`${key} を使う部品がある`, used.includes(key), true)
}

if (failed > 0) {
  console.error(`rowLook.test.ts: ${failed} 件失敗`)
  throw new Error(`${failed} 件失敗`)
}
console.log('rowLook.test.ts: ok')
