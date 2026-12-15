// latex.ts の順序と凸性の書き方のテスト（文書 13 の PO0・PO1）: 上界・下界の集合 ub(S)・lb(S)、極大元・極小元、集合の sup・inf・max・min、エピグラフ epi f・hypo f。実行: npm test
import { latexToText } from './latex.ts'

let failures = 0
function check(name: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) !== JSON.stringify(want)) {
    failures++
    console.log(`NG  ${name}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
  }
}
function throws(name: string, f: () => unknown, part: string) {
  try {
    f()
    failures++
    console.log(`NG  ${name}: 誤りにならない`)
  } catch (e) {
    if (!String(e).includes(part)) {
      failures++
      console.log(`NG  ${name}: ${String(e)}`)
    }
  }
}
const t = (latex: string) => latexToText(latex).replace(/\s+/g, '')

// ---- 上界・下界の集合と極大元・極小元（\operatorname{…}）。下付きは順序の関係 ----
check('ub(S)', t(String.raw`\operatorname{ub}(S)`), '@ub(S)')
check('ub \\left(S\\right)', t(String.raw`\operatorname{ub}\left(S\right)`), '@ub(S)')
check('ub S（括弧なしの名前）', t(String.raw`\operatorname{ub}S`), '@ub(S)')
check('lb(S)', t(String.raw`\operatorname{lb}(S)`), '@lb(S)')
check('maximal(S)', t(String.raw`\operatorname{maximal}(S)`), '@maximal(S)')
check('minimal(A_1)', t(String.raw`\operatorname{minimal}(A_1)`), '@minimal(A_1)')
check('ub_R(S)', t(String.raw`\operatorname{ub}_{R}(S)`), '@ub(S,R)')
check('ub_≼(S)', t(String.raw`\operatorname{ub}_{\preceq}\left(S\right)`), '@ub(S,≼)')
check('\\mathrm{ub}', t(String.raw`\mathrm{ub}(S)`), '@ub(S)')
check('有限集合の引数', t(String.raw`\operatorname{maximal}\left(\{1,2,3\}\right)`), '@maximal(⦃1,2,3⦄)')
check('波括弧だけの引数', t(String.raw`\operatorname{ub}\{1,2,3\}`), '@ub(⦃1,2,3⦄)')
check('内包表記の引数', t(String.raw`\operatorname{ub}\left(\left\{(x,y)\mid x^2+y^2\le1\right\}\right)`), '@ub(⦃(x,y)∣x^(2)+y^(2)<=1⦄)')
check('所属', t(String.raw`(x,y)\in\operatorname{ub}(S)`), '(x,y)∈@ub(S)')
check('定義の行', t(String.raw`U=\operatorname{ub}(S)`), 'U=@ub(S)')
throws('引数が無い', () => latexToText(String.raw`\operatorname{ub}`), 'ub(S) のように集合を括弧に入れて')
throws('関係でない下付き', () => latexToText(String.raw`\operatorname{ub}_{12}(S)`), '順序の関係の記号')

// ---- 集合の sup・inf・max・min ----
check('\\sup S', t(String.raw`\sup S`), '@supof(S)')
check('\\inf S', t(String.raw`\inf S`), '@infof(S)')
check('\\sup\\left(S\\right)', t(String.raw`\sup\left(S\right)`), '@supof(S)')
check('\\sup_≼ S', t(String.raw`\sup_{\preceq}S`), '@supof(S,≼)')
check('\\sup_R S_1', t(String.raw`\sup_{R}S_1`), '@supof(S_1,R)')
check('\\max S', t(String.raw`\max S`), '@maxof(S)')
check('\\min(S)', t(String.raw`\min(S)`), '@minof(S)')
check('\\max\\left(S\\right)', t(String.raw`\max\left(S\right)`), '@maxof(S)')
check('式の中', t(String.raw`y=\sup A+1`), 'y=@supof(A)+1')
check('点の定義', t(String.raw`P=\sup S`), 'P=@supof(S)')
throws('\\sup だけ', () => latexToText(String.raw`\sup`), '\\sup S のように集合の名前')

// ---- 変えてはいけないもの: 2 つの数の max、範囲の上の最大、NAND の \uparrow ----
check('\\max(a,b)', t(String.raw`\max(a,b)`), 'max(a,b)')
check('y=\\max(x,1)', t(String.raw`y=\max\left(x,1\right)`), 'y=max(x,1)')
check('\\sup_{t∈[a,b]}', t(String.raw`\sup_{t\in[0,1]}t^2`), '@max(t,0,1)t^(2)')
check('\\min_{t∈[a,b]}', t(String.raw`\min_{t\in[0,1]}t^2`), '@min(t,0,1)t^(2)')
check('\\uparrow は NAND', t(String.raw`p\uparrow q`), 'p⊼q')
// 上の集合は新しい記号無しで {p | a ≼ p}（D13）
check('上の集合', t(String.raw`\{p\mid a\preceq p\}`), '⦃p∣a≼p⦄')

// ---- エピグラフ・ハイポグラフ（文書 13 の PO1・D16）: {(x, y) ∣ y ≥ f(x)}・≤ に開くだけ ----
const epiSet = t(String.raw`\left\{\left(x,y\right)\mid y\ge f\left(x\right)\right\}`)
check('epi f', t(String.raw`\operatorname{epi}f`), '⦃(x,y)∣y>=f(x)⦄')
check('epi f は内包表記と同じ', t(String.raw`\operatorname{epi}f`), epiSet)
check('epi(f)', t(String.raw`\operatorname{epi}(f)`), '⦃(x,y)∣y>=f(x)⦄')
check('epi\\left(f\\right)', t(String.raw`\operatorname{epi}\left(f\right)`), '⦃(x,y)∣y>=f(x)⦄')
check('\\mathrm{epi} g_1', t(String.raw`\mathrm{epi}\,g_1`), '⦃(x,y)∣y>=g_1(x)⦄')
check('hypo f', t(String.raw`\operatorname{hypo}f`), '⦃(x,y)∣y<=f(x)⦄')
check('定義の行 E = epi f', t(String.raw`E=\operatorname{epi}f`), 'E=⦃(x,y)∣y>=f(x)⦄')
check('所属', t(String.raw`(1,2)\in\operatorname{epi}f`), '(1,2)∈⦃(x,y)∣y>=f(x)⦄')
throws('epi だけ', () => latexToText(String.raw`\operatorname{epi}`), 'epi f のように関数の名前')
throws('epi の後が式', () => latexToText(String.raw`\operatorname{epi}\left(x^2\right)`), 'epi f のように関数の名前')
// 劣位集合は今の書き方のまま
check('劣位集合', t(String.raw`\left\{x\mid f\left(x\right)\le c\right\}`), '⦃x∣f(x)<=c⦄')

if (failures > 0) throw new Error(`${failures} 個のテストが失敗`)
console.log('latexOrder: すべて成功')
