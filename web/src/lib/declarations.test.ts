// declarations.ts のテスト（docs/plan-complex-nd.md の CN6）。実行: npm test
import { declarationKeys, declarationsFor, declaredLetters, resolveDeclarations, restoredBound, savedBound, type Bound, type DeclarationRow } from './declarations.ts'
import { latexToText } from './latex.ts'

let failures = 0
function check(name: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) !== JSON.stringify(want)) {
    failures++
    console.log(`NG  ${name}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
  }
}
const r = String.raw

// ---- 宣言の形の行 ----
const letters = (latex: string) => declaredLetters(latexToText(latex))
check('ℂ²', letters(r`(z,w)\in\mathbb{C}^2`), ['z', 'w'])
check('ℂ×ℂ', letters(r`\left(z,w\right)\in\mathbb{C}\times\mathbb{C}`), ['z', 'w'])
check('ℝ⁴', letters(r`(x,y,z,w)\in\mathbb{R}^4`), ['x', 'y', 'z', 'w'])
check('ℝ²', letters(r`(x,y)\in\mathbb{R}^2`), ['x', 'y'])
check('ℂ×ℝ', letters(r`(z,t)\in\mathbb{C}\times\mathbb{R}`), ['z', 't'])
check('ℝ²×ℂ', letters(r`(x,y,z)\in\mathbb{R}^2\times\mathbb{C}`), ['x', 'y', 'z'])
check('番号', letters(r`(z_1,z_2)\in\mathbb{C}^2`), ['z_1', 'z_2'])
check('ギリシャ文字', letters(r`(\zeta,\eta)\in\mathbb{C}^2`), ['{zeta}', '{eta}'])
check('1 文字', letters(r`z\in\mathbb{C}`), ['z'])
check('並べて', letters(r`z,w\in\mathbb{C}`), ['z', 'w'])
check('2 つ', letters(r`z\in\mathbb{C},\ t\in\mathbb{R}`), ['z', 't'])
for (const no of [
  r`(1,2)\in\mathbb{R}^2`, r`z\in\{1,2\}`, r`x\in\mathbb{Q}`, r`(z,w)\in\mathbb{Q}^2`, r`w^2=z^3-z`, r`(z+1,w)\in\mathbb{C}^2`, r`x\in[0,1]`,
  r`\{(z,w)\in\mathbb{C}^2\mid zw=1\}`, r`\left|z\right|=1,\ z\in\mathbb{C}`, r`z\in\mathbb{C}\setminus\{0\}`, r`f(z)\in\mathbb{C}`,
])
  check(`宣言でない ${no}`, letters(no), [])

// ---- どの行がどの宣言を使うか ----
const C2 = '(z,w)∈ℂ^(2)'
const R4 = '(x,y,z,w)∈ℝ^(4)'
/** 行の並び（# で始まるのはメモ）→ 行ごとの宣言 */
const used = (...rows: string[]) => {
  const list: DeclarationRow[] = rows.map((t, id) => (t.startsWith('#') ? { id, text: null, note: t.slice(1) } : { id, text: t }))
  const map = declarationsFor(list)
  return rows.map((_, id) => map.get(id) ?? [])
}

check('宣言が無ければ何も渡さない', used('zw=1', 'w=z^(2)', '#z と w'), [[], [], []])
check('1 つなら全体に（上の行にも、ほかのまとまりにも）', used('zw=1', '#a', C2, '#b', 'y=x'), [[C2], [], [C2], [], [C2]])
const two = ['#楕円曲線', C2, 'w^(2)=z^(3)-z', '#超球面', R4, 'x^(2)+w^(2)=1', '#続き', 'zw=1', 'x=1']
const [ec, sphere] = [`@declared(楕円曲線)${C2}`, `@declared(超球面)${R4}`]
check('まとまりごと', used(...two), [[], [ec], [ec], [], [sphere], [sphere], [], [sphere], [sphere]])
check('関わらない行には、選ぶ宣言を渡さない', used(...two, 't=1')[9], [])
check('上のまとまりが先、無ければ下', used('zw=1', '#a', C2, '#b', R4, '#c', 'zw=1')[0], [`@declared(a)${C2}`])
check('上のまとまりが先', used('zw=1', '#a', C2, '#b', R4, '#c', 'zw=1')[6], [`@declared(b)${R4}`])
check('まとまりが同じなら、両方渡す（食い違いは計算エンジンが言う）', used(C2, R4, 'zw=1'), [[C2, R4], [C2, R4], [C2, R4]])
check('メモの前と、名前の無いメモ', used(C2, 'zw=1', '#', R4, 'zw=1').map((l) => l[0]?.slice(0, 18)), ['@declared(一覧の始め)(z', '@declared(一覧の始め)(z', undefined, '@declared(1 つ目のメモ)(', '@declared(1 つ目のメモ)('].map((s) => s?.slice(0, 18)))
check('名前の括弧は全角に', used(`#f(z) の図`, C2, '#b', R4, 'zw=1')[1], [`@declared(f（z） の図)${C2}`])
check('重ならない文字は、両方の宣言', used('#a', C2, '#b', '(u,v)∈ℂ^(2)', 'uv=1')[4], [C2, '(u,v)∈ℂ^(2)'])
check('z₁ は z と別', used('#a', C2, '#b', '(z,t)∈ℂ×ℝ', '#c', 'z_1=1', 'z=1').slice(5), [[], ['@declared(b)(z,t)∈ℂ×ℝ']])

// ---- 消す・書きかえる・取り消す: 前と同じ並びなら、前と同じ印 ----
const keys = (rows: string[], taken: string[] = []) => {
  const list: DeclarationRow[] = rows.map((t, id) => (t.startsWith('#') ? { id, text: null, note: t.slice(1) } : { id, text: t }))
  return [...declarationKeys(declarationsFor(list), taken)]
}
check('消すと、使う宣言が無くなる', keys(['', 'zw=1']), [])
check('戻すと同じ', keys(two), keys([...two]))
check('スライダーができると変わる', JSON.stringify(keys([C2, 'zw=1'])) === JSON.stringify(keys([C2, 'zw=1'], ['z'])), false)
check('関わらないスライダーでは変わらない', keys([C2, 'zw=1'], ['a', 'z1']), keys([C2, 'zw=1']))
check('番号の名前は z1 で届く', JSON.stringify(keys(['(z_1,z_2)∈ℂ^(2)'])) === JSON.stringify(keys(['(z_1,z_2)∈ℂ^(2)'], ['z1'])), false)

/** 一覧を順に書き換えて、最後の `at` 番の行の、宣言の行と覚え（行の id は並びの番号のまま） */
const history = (at: number, ...steps: string[][]) => {
  let bound = new Map<number, Bound>()
  let lines = new Map<number, string[]>()
  for (const rows of steps) {
    const now = resolveDeclarations(rows.map((t, id) => (t.startsWith('#') ? { id, text: null, note: t.slice(1) } : { id, text: t, bound: bound.get(id) })))
    ;({ lines, bound } = now)
  }
  return { lines: lines.get(at) ?? [], bound: bound.get(at) }
}
const both = ['#a', C2, 'zw=1', '#b', R4]
const gone = ['#a', '', 'zw=1', '#b', R4]
check('初めから無ければ、1 つだけの宣言が効く', history(2, gone).lines, [R4])
check('消したら、ほかのまとまりへ移らない', history(2, both, gone).lines, [`@undeclared(b)${C2}`])
check('取り消すと戻る', history(2, both, gone, both).lines, history(2, both).lines)
check('ほかの行に同じ宣言を書いても戻る', history(2, both, gone, ['#a', '', 'zw=1', '#b', R4, '#c', C2]).lines, [`@declared(b)${R4}`])
check('自分のまとまりに新しい宣言を書けば、それを使う', history(2, both, gone, ['#a', '(z,w)∈ℂ×ℝ', 'zw=1', '#b', R4]).lines, ['@declared(a)(z,w)∈ℂ×ℝ'])
check('同じ行を書き換えた宣言には付いていく', history(3, [C2, '#a', 'x=1', 'zw=1'], ['(z,w)∈', '#a', 'x=1', 'zw=1'], ['(z,w)∈ℂ×ℝ', '#a', 'x=1', 'zw=1']).lines, ['(z,w)∈ℂ×ℝ'])
check('近い宣言を足したら、名前を添えて移る', history(4, [C2, '#a', '', '#b', 'zw=1'], [C2, '#a', R4, '#b', 'zw=1']).lines, [`@declared(a)${R4}`])
check('まとまりが 1 つなら、消した後の宣言は新しく効く', history(1, [C2, 'zw=1'], ['', 'zw=1'], [R4, 'zw=1']).lines, [R4])
check('行を空にしたら忘れる', history(2, both, ['#a', '', '', '#b', R4], gone).lines, [R4])
// 保存 → 読み直し（行の id は変わる）
const reopen = (b: Bound | undefined) => restoredBound(JSON.parse(JSON.stringify({ d: savedBound(b) })).d)
check('消した後に保存して開いても、移らない', resolveDeclarations(gone.map((t, k) => (t.startsWith('#') ? { id: 90 + k, text: null, note: t.slice(1) } : { id: 90 + k, text: t, bound: k === 2 ? reopen(history(2, both, gone).bound) : undefined }))).lines.get(92), [`@undeclared(b)${C2}`])
check('開いた後も使える', resolveDeclarations([{ id: 7, text: C2 }, { id: 8, text: null, note: 'a' }, { id: 9, text: 'zw=1', bound: reopen(history(2, both).bound) }]).lines.get(9), [C2])
check('壊れた覚え', [restoredBound(3), restoredBound({ z: 5 }), restoredBound({ z: 'z=1' }), restoredBound({}), restoredBound([C2])], [undefined, undefined, undefined, undefined, undefined])

if (failures > 0) {
  console.log(`declarations: ${failures} 個の失敗`)
  throw new Error('declarations')
}
console.log('declarations: ok')
