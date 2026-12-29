// 様相 ◇P・□P・開集合の代数・平面の部分空間（文書 32 の BA10）の LaTeX が、計算エンジンの文（core/tests/bool_modal.rs の式）になる。
// ⚙ が使う行の種類と点の名前・行の名前も。実行: npm test
import { latexToSetText, latexToText } from './latex.ts'
import { readsAsPair } from './views/lineMark.ts'
import { modalPoints, modalRow } from './modalView.ts'
import { READY_FEATURES, VIEW_KEYS, viewDefinitionName } from './views/viewNames.ts'
import type { PlotItem } from './types.ts'

let failures = 0
const same = (what: string, got: unknown, want: unknown) => {
  if (JSON.stringify(got) === JSON.stringify(want)) return
  failures++
  console.log(`NG  ${what}: ${JSON.stringify(got)}（答え ${JSON.stringify(want)}）`)
}
const clean = (f: (s: string) => string, latex: string) => {
  try {
    return f(latex).replace(/\s+/g, '')
  } catch (e) {
    return `誤り: ${e instanceof Error ? e.message : String(e)}`
  }
}

const raw = String.raw
/** LaTeX・文・行の名前（定義の行だけ） */
const rows: [string, string, string?][] = [
  [raw`\Diamond_RP`, '◇_(R)P'],
  [raw`\Box_RP`, '□_(R)P'],
  [raw`\Box_{R}\Box_{R}P`, '□_(R)□_(R)P'],
  [raw`\Box_{\le}P`, '□_(<=)P'],
  [raw`\Diamond P`, '◇P'],
  [raw`1\in\Box_RP`, '1∈□_(R)P'],
  [raw`\#\Box_RP`, '{count}□_(R)P'],
  [raw`Q=\Box_RP`, 'Q=□_(R)P', 'Q'],
  // 関数に掛かる □ は、ダランベール演算子のまま
  [raw`\Box u\left(x,y,t\right)`, '@dalembertu(x,y,t)'],
  // 部分集合を動く ∀・∃
  [raw`\forall P\subseteq W\left(\Box_RP\subseteq P\right)`, '@forall(P∈{cal_P}(W))□_(R)P⊆P'],
  [raw`\exists P\subseteq\left\{0,1\right\}\left(\Box_RP=P\right)`, '@exists(P∈{cal_P}(⦃0,1⦄))□_(R)P=P'],
  [raw`\operatorname{Up}\left(W,\le\right)`, '{Up}(W,<=)'],
  [raw`T=\operatorname{Up}\left(R\right)`, 'T={Up}(R)', 'T'],
  [raw`K=\left(\operatorname{Up}\left(W,R\right),\subseteq\right)`, 'K=({Up}(W,R),⊆)', 'K'],
  [raw`K=\left(\mathcal O\left(\mathbb R\right),\subseteq\right)`, 'K=({cal_O}(ℝ),⊆)', 'K'],
  [raw`K=\left(\mathcal O\left(\mathbb R\right),\cap,\cup,U\mapsto\operatorname{int}\left(\mathbb R\setminus U\right),\varnothing,\mathbb R\right)`, 'K=({cal_O}(ℝ),∩,∪,U↦@interior(ℝ∖U),∅,ℝ)', 'K'],
  [raw`\lnot_K\lnot_KU=U`, '¬_(K)¬_(K)U=U'],
  [raw`a=\operatorname{span}\left\{\left(1,0\right)\right\}`, 'a=@span((1,0))', 'a'],
  [raw`L=\operatorname{Sub}\left(a,b,c\right)`, 'L={Sub}(a,b,c)', 'L'],
  [raw`L=\left(\left\{\left\{0\right\},a,b,c,\mathbb R^2\right\},\cap,+,{}^\perp,\left\{0\right\},\mathbb R^2\right)`, 'L=(⦃⦃0⦄,a,b,c,ℝ^(2)⦄,∩,+,()^(⟂),⦃0⦄,ℝ^(2))', 'L'],
  [raw`a\land_L\left(b\lor_Lc\right)`, 'a∧_(L)(b∨_(L)c)'],
  [raw`a^\perp`, 'a^(⟂)'],
]
for (const [latex, want, name] of rows) {
  same(latex, clean(latexToText, latex), want)
  same(`新しい行 ${latex}`, clean(latexToSetText, latex), want)
  if (name) same(`${latex} の名前`, viewDefinitionName(latexToText(latex)), name)
}
// ℝ の部分集合を動く文も、冪集合を動く文に直す（調べ切れるかは計算エンジンが言う）
same('∀A⊆ℝ', clean(latexToText, raw`\forall A\subseteq\mathbb R\left(A=A\right)`), '@forall(A∈{cal_P}(ℝ))A=A')

// 「点｜区間」の選択は、数 2 つの組の行だけ
same('点｜区間', [raw`U=(-1,0)`, raw`K=\left(\operatorname{Up}\left(W,R\right),\subseteq\right)`, raw`K=\left(\mathcal O\left(\mathbb R\right),\subseteq\right)`, raw`K=(D,\preceq)`].map(readsAsPair), [true, false, false, false])

// キーで入る式は、空欄を埋めれば読める
same('キーを出す', READY_FEATURES.includes('modal'), true)
const keys = VIEW_KEYS.filter((k) => k.feature === 'modal')
same('キーの数', keys.length >= 5, true)
for (const key of keys) {
  for (const k of [key, ...(key.variants ?? [])]) {
    const got = clean(latexToSetText, k.insert.replaceAll('#?', 'P'))
    if (got.startsWith('誤り')) same(`キー ${k.label}: ${got}`, got, '読める')
  }
}

const row = (kind: string, tags: string[] = []) => ({ kind, scene: { points: [{ tags: [] }, { tags }] } }) as unknown as PlotItem
const figure = row('矢印の図の上の □P（点 2 個のうち 1 個: {3}）', ['0 からの矢印の先 1 が P に入らないので、□P に入らない', '3 からは矢印が出ていないので、□P に入る'])
same('矢印の図の行', [modalRow(figure), modalPoints(figure)], ['set', ['0', '3']])
same('点の絵の行', modalRow(row('像集合（数直線・入力 2 組 → 点 2 個）')), 'set')
same('名前つきの束の行', modalRow(row('L の定義（平面の部分空間の束 L（元 5 個: {0}・a・b・c・ℝ²））')), 'lattice')
same('束の行', modalRow(row('平面の部分空間の束 L（元 5 個: {0}・a・b・c・ℝ²）')), 'lattice')
for (const kind of ['成り立たない（偽）: 左辺は a、右辺は {0}', 'span{(1, 0)}、y = 0（1 次元。直線）', '']) same(`項目の無い行「${kind}」`, modalRow(row(kind)), null)

if (failures > 0) throw new Error(`${failures} 件失敗`)
console.log('modalView.test.ts: ok')
