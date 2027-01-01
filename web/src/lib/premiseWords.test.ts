// 条件の行の説明（views/premiseWords.ts）: 下の行の条件に使う行は「偽」と言わない。図の無い答えには座標系の案内を出さない
import { figurelessKind, PREMISE, rowWords } from './views/premiseWords.ts'

let failures = 0
function check(name: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) === JSON.stringify(want)) return
  failures++
  console.log(`NG  ${name}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
}
const R = String.raw
const row = (latex: string, text: string, premise = true, assumed = false) => rowWords(text, { latex, premise, assumed })
const never = 'いつでも成り立つ式ではありません（偽）。反例: w = 0.7 + 0.9i · 3 ms'

check('|w|<1 は条件の行', row('|w|<1', never), `${PREMISE}。いつも成り立つ式ではありません（反例: w = 0.7 + 0.9i） · 3 ms`)
check('反例の無い文', row('|w|<1', 'いつでも成り立つ式ではありません（偽） · 3 ms'), `${PREMISE} · 3 ms`)
check('文の言い方', row(R`\operatorname{Re}z>0`, 'いつでも成り立つ文ではない（偽）。反例: z = −1 · 3 ms'), `${PREMISE}。いつも成り立つ式ではありません（反例: z = −1） · 3 ms`)
check('ω³=1', row(R`\omega^3=1`, '成り立たない（偽）。反例: ω = 2（条件 ω ≠ 1） · 3 ms'), `${PREMISE} · 3 ms`)
check('a⃗·b⃗=0', row(R`\vec a\cdot\vec b=0`, '成り立たない（偽）。反例: a = (1, 0)、b = (1, 0) · 3 ms', true, true), `${PREMISE}。いつも成り立つ式ではありません（反例: a = (1, 0)、b = (1, 0)） · 3 ms`)
check('上の行だけからは決まらない行', row('ab=2', '上の行だけからは決まりません（a = 1、b = 2 では成り立ち、a = 0、b = 3 では成り立ちません） · 3 ms'), `${PREMISE} · 3 ms`)
check('実数では成り立たない行', row(R`\alpha\beta=5`, '実数の α、β では、上の行と同時には成り立ちません（α、β が複素数のときは調べていません） · 3 ms'), `${PREMISE} · 3 ms`)
const chance = '成り立たない（偽）。どの確率変数でも成り立つわけではありません。反例: X がいつも 0 を取り、μ = 0、σ = 2 のとき、左辺 0・右辺 4 · 3 ms'
for (const latex of [R`V[X]=\sigma^2`, R`\operatorname{Var}(X)=\sigma^{2}`, R`V\left[X\right]=4`]) check(`平均・分散の名前 ${latex}`, row(latex, chance), `${PREMISE} · 3 ms`)
check('分散の主張', row(R`V[X+Y]=V[X]+V[Y]`, chance), chance)
check('スライダーの混ざった条件', row('a+b=c', '成り立たない（偽）（a = 2 のとき）。反例: b = 9、c = -1 · 3 ms', true, true), `${PREMISE}。いつも成り立つ式ではありません（反例: b = 9、c = -1） · 3 ms`)
const second = '成り立たない（偽）。上の 2 行を条件にすると、反例があります: cos β = 0.894427、sin β = 0.447214、a = −1、b = 2'
check('sin β=a/r は、偽のまま条件とも言う', row(R`\sin\beta=\frac ar`, `${second} · 101 ms`), `${second}。下の行では、この式も条件にしています · 101 ms`)
check('下に使う行が無ければ偽だけ', row(R`\sin\beta=\frac ar`, `${second} · 101 ms`, false), `${second} · 101 ms`)
check('真はそのまま', row('|zw|=|z||w|', '成り立つ（真） · 3 ms'), '成り立つ（真） · 3 ms')

// 下に使う行が無いとき: 1 文字と数の不等式は、まだ使われていない条件。ほかの式は、偽の主張のまま
const unused = '文字の条件の式（下の行に主張を書くと、この条件のもとでの真偽を答えます）。成り立たない例: w = 0.7 + 0.9i · 3 ms'
for (const latex of ['|w|<1', R`\left|w\right|\le1`, '0<w', R`0<|w|<1`, R`\operatorname{Re}w>0`, R`\operatorname{Re}(w)>0`, R`\lvert\alpha\rvert\geq2`, R`w\ne0`]) {
  check(`使う行の無い条件 ${latex}`, row(latex, never, false), latex === '0<w' ? never : unused)
}
for (const latex of [R`|w|\le w`, '|z+w|=|z|+|w|', '|z+w|<1', R`\overline{w}=w`, 'w^2>0']) check(`主張 ${latex}`, row(latex, never, false), never)

for (const kind of ['成り立つ（真）', '成り立たない（偽）。反例: a = 1', '真か偽か、この方法では決められません', never, '上の 2 行だけからは決まりません', 'r・d の範囲の宣言（0 ≤ r < d）。r・d を使うほかの行の、条件として使います', 'd、n、q、r についての条件です（どの値でも成り立つわけではありません）', '見えている範囲では成り立つ']) check(`図の無い答え ${kind}`, figurelessKind(kind), true)
for (const kind of ['曲線 r = 1 + cos θ', '曲面 z = r cos θ', '上半球面', '陰関数の曲面']) check(`図 ${kind}`, figurelessKind(kind), false)

if (failures) throw new Error(`${failures} 件の失敗`)
console.log('premiseWords: OK')
