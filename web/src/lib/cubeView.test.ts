// ブール関数の立方体（文書 32 の BA3）: ⚙ を出す行・変数の名前・0・1 の組の番号・キーとサンプルの式の読み方。node --experimental-strip-types で流す
import { bitOf, codeOf, cubeRow, cubeSize, cubeVariables, flipBit } from './cubeView.ts'
import { latexToSetText, latexToText } from './latex.ts'
import { SAMPLES } from './samples/views/cube.ts'
import { READY_FEATURES, TYPED_VIEW_NAMES, VIEW_KEYS } from './views/viewNames.ts'
import type { PlotItem } from './types.ts'

let failures = 0
function check(name: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) !== JSON.stringify(want)) {
    failures++
    console.log(`NG  ${name}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
  }
}
const R = String.raw
const row = (latex: string, n: number, kind = `0・1 の値の ${2 ** n} 点（${n} 変数の立方体）`, feature = 'cube') =>
  ({ latex, kind, scene: { feature, points: [{ pieces: Array.from({ length: 2 ** n }, (_, k) => k) }, { pieces: [] }], cells: null } }) as unknown as PlotItem

// 1. 行の種類と変数
const F = R`f\left(x,y,z\right)=\left(x\land\lnot y\right)\lor z`
check('関数', cubeRow(row(F, 3)), 'function')
check('微分', cubeRow(row('D_xf', 3, 'ブール微分（x を反転すると値が変わる辺）: 4 本のうち 1 本')), 'change')
check('2 階', cubeRow(row('D_xD_yf', 3, '2 階のブール微分（x, y の面で、角の値の ⊕ が 1 の所）: 2 枚のうち 1 枚')), 'change')
check('向き', cubeRow(row(R`D_{(1,1,0)}f`, 3, '向き (1, 1, 0) の差分（x, y を同時に反転すると値が変わる組）: 4 組のうち 1 組')), 'change')
check('解', cubeRow(row(R`\frac{\partial f}{\partial x}=\lnot y`, 2, '解 f は 4 個。その 1 つ x ⊕ xy')), 'solution')
check('解なし', cubeRow(row(R`\frac{\partial f}{\partial x}=x`, 2, '解 f はありません（右辺が x で変わるため）')), 'change')
check('ほかの機能', cubeRow(row('y=x', 1, '', 'data')), null)
check('変数の数', [cubeSize(row(F, 3)), cubeSize({ latex: '', scene: { feature: 'cube', points: [], cells: { w: 16, h: 32 } } } as unknown as PlotItem)], [3, 9])
check('左辺の引数', cubeVariables(row(F, 3)), ['x', 'y', 'z'])
check('添字のある引数', cubeVariables(row(R`f\left(p_1,p_{2}\right)=p_1\land p_2`, 2)), ['p_1', 'p_2'])
check('名前だけ', cubeVariables(row(R`\operatorname{cube}\left(f\right)`, 2)), ['1 番目', '2 番目'])
check('解の座標', cubeVariables(row(R`\frac{\partial f}{\partial x}=\lnot y`, 2, '解 f は 4 個。その 1 つ x')), ['x', 'y'])

// 2. 組の番号: 先頭の変数がいちばん上のビット（110 = 6）
check('ビット', [0, 1, 2].map((k) => bitOf(3, 6, k)), [true, true, false])
check('入れ替え', [flipBit(3, 6, 0), flipBit(3, 6, 2), flipBit(3, 0, 1)], [2, 7, 2])
check('範囲の外は既定', [codeOf(undefined, 3, 7), codeOf(8, 3, 0), codeOf('4', 3, 0), codeOf(1.5, 3, 0)], [7, 0, 4, 0])

// 3. キーと、打った字
check('キーを出す', READY_FEATURES.includes('cube'), true)
check('打った字', ['cube', 'Inf', 'anf', 'maj'].filter((n) => TYPED_VIEW_NAMES.includes(n)), ['cube'])
const keys = VIEW_KEYS.filter((k) => k.feature === 'cube')
check('キーの数', keys.map((k) => k.label), ['cube', 'Inf', 'anf', 'maj', 'Dᵥf'])
for (const insert of keys.flatMap((k) => [k.insert, ...(k.variants ?? []).map((v) => v.insert)])) {
  // 空欄を f か 1 で埋めて、行として読める
  const text = insert.replace(/#\?/g, insert.startsWith('D_') ? '1' : 'f')
  for (const read of [latexToText, latexToSetText]) {
    try {
      read(text)
    } catch (e) {
      check(`キー ${insert}`, String(e), '読める')
    }
  }
}

// 4. 書き方ごとの、計算エンジンの文（core/tests/bool_cube.rs の式）
for (const [latex, want] of [
  [R`D_{e_1}f`, 'D_(e_1)f'],
  [R`D_{\left(1,1,0\right)}f`, '@ddir((1,1,0))f'],
  [R`D_xD_yf`, 'D_(x)D_(y)f'],
  [R`\operatorname{Inf}_{x}\left(f\right)=\frac14`, '{Inf}_(x)(f)=((1)/(4))'],
  [R`\sum_{i=1}^{3}\operatorname{Inf}_i\left(f\right)`, '@sum(i,1,3){Inf}_(i)(f)'],
  [R`\operatorname{cube}\left(\operatorname{anf}\left(f\right)\right)`, '{cube}({anf}(f))'],
  [R`\frac{\partial f}{\partial x}=\lnot y\land\lnot z`, '@diff(x)f=¬y∧¬z'],
  [R`f\left(x,y,z\right)\oplus f\left(\left(x,y,z\right)\oplus e_1\right)`, 'f(x,y,z)⊕f((x,y,z)⊕e_1)'],
]) {
  for (const read of [latexToText, latexToSetText]) check(latex, read(latex).replace(/\s+/g, ''), want)
}

// 5. サンプルは 4 つ。どれにも動かすものがある
const samples = Object.values(SAMPLES).flat()
check('サンプルの数', samples.length, 4)
check('スライダー', samples.every((s) => s.items.some((i) => i.param !== undefined)), true)

if (failures > 0) throw new Error(`${failures} 件失敗`)
console.log('cubeView.test.ts: ok')
