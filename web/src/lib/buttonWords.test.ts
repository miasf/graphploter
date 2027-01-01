// ボタンの説明の決まりを、部品のソース（.svelte）を読んで確かめる（kc16。docs/ui-layout.md）
//   1. ▶ の説明は playWords.ts で作る（手で「最小値から最大値まで動かす」などと書くと、動き方と食い違う）。止まらずに回る ▶ は「回す」「周」と書けばよい
//   2. 押した状態を aria-pressed で示すボタンは、文を替えない（「元の図に戻す」に替わると、どの図を出しているかが分からない）
//   3. 止める印は ❚❚ だけ
// @ts-expect-error 画面のコードの型の設定には node の型が無い
import { readdirSync, readFileSync } from 'node:fs'
// @ts-expect-error 画面のコードの型の設定には node の型が無い
import { dirname, join } from 'node:path'
// @ts-expect-error 画面のコードの型の設定には node の型が無い
import { fileURLToPath } from 'node:url'

/** ソースの中のボタンの、決まりに合わないわけ（合っていれば空） */
function faults(source: string): string[] {
  const out: string[] = []
  for (const m of source.matchAll(/<button\b[\s\S]*?<\/button\s*>/g)) {
    const b = m[0]
    const play = /'▶'/.test(b)
    if (/[⏸⏯]/u.test(b)) out.push(`止める印が ❚❚ でない: ${b.slice(0, 60)}`)
    if (play) {
      // title= から、ボタンの中身（{on ? '❚❚' …）の手前まで
      const title = b.slice(b.indexOf('title=') < 0 ? b.length : b.indexOf('title='), b.search(/>\s*\{[^{}]*'❚❚'/))
      if (/(自動で動かす|まで動かす|まで進める|まで増やしていく|の往復)/.test(title.replace(/aria-label=[\s\S]*/, ''))) out.push(`▶ の説明を手で書いている: ${title.slice(0, 80)}`)
      continue
    }
    if (/aria-pressed=/.test(b)) {
      const text = /(?:"|'|\}|\w)>\s*\{[^{}]*\? '([^']+)' : '([^']+)'\}\s*<\/button/.exec(b)
      if (text && text[1].length !== text[2].length) out.push(`押すと文が替わる: ${text[1]} / ${text[2]}`)
    }
  }
  return out
}

let failures = 0
const check = (name: string, got: number, want: number, more: unknown = '') => {
  if (got !== want) {
    failures++
    console.log(`NG  ${name}: ${got}（正しくは ${want}）`, more)
  }
}
// 決まりに合うもの・合わないものの対
const PAIRS: [string, string, string][] = [
  ['端で止まる ▶', `<button title={playOnce(on, '0', '1', 4)}>{on ? '❚❚' : '▶'}</button>`, `<button title={on ? '止める' : '0 から 1 まで動かす'}>{on ? '❚❚' : '▶'}</button>`],
  ['往復する ▶', `<button title={playBounce(on, 4)}>{on ? '❚❚' : '▶'}</button>`, `<button title={on ? '止める' : '値を自動で動かす（最小値から最大値まで 4 秒）'}>{on ? '❚❚' : '▶'}</button>`],
  ['繰り返す ▶', `<button title={playAround(on)}>{on ? '❚❚' : '▶'}</button>`, `<button title="最小値から最大値まで自動で動かす">{on ? '❚❚' : '▶'}</button>`],
  ['回る ▶', `<button title={on ? '止める' : '回し続ける'}>{on ? '❚❚' : '▶'}</button>`, `<button title={on ? '止める' : '回し続ける'}>{on ? '⏸' : '▶'}</button>`],
  ['図のボタン', `<button aria-pressed={on} title={on ? back : title}>{label}</button>`, `<button aria-pressed={on}>{on ? '元の図に戻す' : '番号ごとに開く'}</button>`],
  ['入り切り', `<button class:on aria-pressed={on} onclick={flip}>対数</button>`, `<button class:on aria-pressed={on} onclick={flip}>{on ? '部分和を外す' : '部分和を重ねる'}</button>`],
  ['同じ長さの文', `<button aria-pressed={open} onclick={flip}>{open ? '閉じる' : '畳む　'}</button>`, `<button aria-pressed={open} onclick={flip}>{open ? '閉じる' : '小窓を開く'}</button>`],
  ['押した状態の無いボタン', `<button onclick={go}>{back ? '元に戻す' : '定義を開く'}</button>`, `<button aria-pressed={back} onclick={go}>{back ? '戻す' : '定義を開く'}</button>`],
  ['コマの ▶', `<button title={playOnce(on, a, b)}>{on ? '❚❚' : '▶'}</button>`, "<button title={on ? '止める' : `${a} から ${b} まで進める`}>{on ? '❚❚' : '▶'}</button>"],
  ['n を増やす ▶', `<button title={on ? '止める' : '今の n から 64 まで増やして止まる'}>{on ? '❚❚' : '▶'}</button>`, `<button title={on ? '止める' : 'n を 1 から 64 まで増やしていく'}>{on ? '❚❚' : '▶'}</button>`],
]
for (const [name, good, bad] of PAIRS) {
  check(`${name}（合う）`, faults(good).length, 0, faults(good))
  check(`${name}（合わない）`, faults(bad).length, 1, bad)
}

/** そのままでよいもの: サンプルの一覧の［✎ 編集］⇄［完了］は、並べ替えの状態を終えるボタン。軸の［対数］［ふつう］は、並んだ 2 つのボタンの文 */
const KNOWN = [/^押すと文が替わる: 完了 \/ ✎ 編集$/, /^押すと文が替わる: 対数 \/ ふつう$/]
const src = join(dirname(fileURLToPath(import.meta.url)), '..')
const files = (dir: string): string[] => readdirSync(dir, { withFileTypes: true }).flatMap((e: { name: string; isDirectory(): boolean }) => (e.isDirectory() ? files(join(dir, e.name)) : e.name.endsWith('.svelte') ? [join(dir, e.name)] : []))
const all = files(src)
check('部品のファイルを読めた', Number(all.length > 100), 1)
for (const f of all) {
  const bad = faults(readFileSync(f, 'utf8')).filter((w) => !KNOWN.some((k) => k.test(w)))
  check(f.slice(src.length + 1), bad.length, 0, bad)
}

if (failures) throw new Error(`${failures} 件の失敗`)
console.log('buttonWords: OK')
