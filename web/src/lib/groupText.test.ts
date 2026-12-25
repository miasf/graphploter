// 有限の群（文書 42 の ST5）の書き方が、計算エンジン（core/src/groups.rs。テストは core/tests/finite_groups.rs）の読む文になること。
// 実行: npm test -- groupText
import { latexToSetText, latexToText } from './latex.ts'
import { viewDefinitionName } from './views/viewNames.ts'
import { groupGhosts } from './kindReserve.ts'

let failures = 0
function check(name: string, got: unknown, want: unknown) {
  if (got !== want) {
    failures++
    console.log(`NG  ${name}\n    結果: ${got}\n    期待: ${want}`)
  }
}
const bare = (t: string) => t.replace(/\s+/g, ' ').trim()
const R = String.raw

// 保存した行の文・新しく打った行の文（同じなら省く）・行が決める名前
for (const [latex, name, saved, typed] of [
  [R`H\le G`, 'H≤', 'H<=G'],
  [R`H\leqslant S_3`, 'H≤', 'H<=S_3'],
  [R`N_1\trianglelefteq G`, 'N1≤', 'N_1⊴G'],
  [R`H\unlhd\mathbb{Z}/12\mathbb{Z}`, 'H≤', 'H⊴ℤ/12ℤ'],
  [R`H\ntrianglelefteq G`, null, 'H⋬G'],
  [R`K\subseteq G`, 'K≤', 'K⊆G'],
  // 名前でない側・数の不等式は、宣言でない
  [R`x\le y`, null, 'x<=y'],
  [R`A\le 3`, null, 'A<=3'],
  [R`\ker f\trianglelefteq G`, null, '@ker f⊴G'],
  [R`H=\langle4\rangle`, 'H', 'H= @gen(4)'],
  [R`H=\left\langle\left(1\ 2\right),\left(1\ 2\ 3\right)\right\rangle`, 'H', 'H= @dot((1 2),(1 2 3))'],
  [R`\langle4\rangle_G`, null, '{gen_G}(4)'],
  [R`\langle4,6\rangle_G`, null, '@dot(4,6)_(G)'],
  [R`\langle a,b\rangle`, null, '@dot(a,b)'],
  [R`G=D_4`, 'G', 'G=D_4'],
  [R`Q=S_4/V_4`, 'Q', 'Q=S_4/V_4'],
  [R`C=Z(D_4)`, 'C', 'C=Z(D_4)'],
  [R`\left[G:H\right]`, null, '[G:H]'],
  [R`gHg^{-1}=H`, null, 'gHg^(-1)=H'],
  [R`f:\mathbb Z/6\mathbb Z\to\mathbb Z/4\mathbb Z`, 'f→', '@groupmap(f;ℤ/6ℤ;ℤ/4ℤ)'],
  [R`\varphi\colon\mathbb{Z}/4\mathbb{Z}\to S_4,\ k\mapsto\left(1\ 2\ 3\ 4\right)^k`, 'phi→', '@groupmap(phi;ℤ/4ℤ;S_4;k;(1 2 3 4)^(k))'],
  [R`h\colon(\mathbb{Z}/8\mathbb{Z})^\times\to\{1,-1\}`, 'h→', '@groupmap(h;(ℤ/8ℤ)^(×);(1,-1))', '@groupmap(h;(ℤ/8ℤ)^(×);⦃1,-1⦄)'],
  // 名前だけの宣言・矢印の写像は、今までの文
  [R`f:G\to K`, null, 'f:G→K'],
  [R`f:\mathbb{Z}/6\mathbb{Z}\to\mathbb{Z}/6\mathbb{Z},\ x\mapsto2x`, 'f', '@arrow f= ⦃(x,y)∣((x,y)∈ℤ/6ℤ×ℤ/6ℤ)∧(y=2x)⦄', '@arrow f=⦃(x,y)∣((x,y)∈ℤ/6ℤ×ℤ/6ℤ)∧(y=2x)⦄'],
  [R`\operatorname{sgn}:S_4\to\{1,-1\}`, 'sgn→', '@op(sign;S_4;(1,-1))', '@op(sign;S_4;⦃1,-1⦄)'],
  [R`G\curvearrowright X`, '↷', 'G↷X'],
  [R`g\cdot x=gxg^{-1}`, 'g·', 'g*x=gxg^(-1)'],
  [R`\sigma\cdot k=\sigma\left(k\right)`, 'sigma·', 'sigma *k= sigma (k)'],
  [R`a\cdot x=3`, null, 'a*x=3'],
] as const) {
  check(`保存 ${latex}`, bare(latexToText(latex)), saved)
  check(`入力 ${latex}`, bare(latexToSetText(latex)), typed ?? saved)
  if (!latex.includes('mapsto2x')) check(`名前 ${latex}`, viewDefinitionName(latexToSetText(latex)), name)
}

// 説明の高さを取る写し: スライダーを使う行だけ。元の数が違っても同じ文
const ghost = (t: string, sliders: string[]) => groupGhosts(t, sliders)?.join()
check('写し（スライダーなし）', ghost('剰余類 {1, 5}（元 2 個） · 3 ms', []), undefined)
check('写し（元の数）', ghost('剰余類 {1, 5}（元 2 個） · 3 ms', ['a']), ghost('剰余類 {1, 3, 5, 7}（元 4 個） · 3 ms', ['a']))
check('写し（真偽）', ghost('成り立つ（真） · 3 ms', ['a']), ghost('成り立たない（偽）。反例: g = (1 2) · 3 ms', ['a']))

if (failures > 0) throw new Error(`${failures} 件失敗`)
console.log('groupText: すべて成功')
