// 上積分・振れ幅・全変動・スティルチェス積分（文書 28 の RL4b）の読みと、⚙ を出す行・サンプルの決まり。実行: npm test -- darbouxView
import { latexToText } from './latex.ts'
import { hasFeature } from './views/features.ts'
import { SAMPLES } from './samples/views/darboux.ts'

const raw = String.raw
let failures = 0
function check(name: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) !== JSON.stringify(want)) {
    failures++
    console.log(`NG  ${name}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
  }
}

// 1. LaTeX から計算エンジンの文へ（空白は除いて比べる）
for (const [latex, text] of [
  [raw`\overline{\int_{0}^{1}}f\left(x\right)\,dx`, '@upint(x,0,1)(f(x))'],
  [raw`\underline{\int_{0}^{1}}f\left(x\right)\,dx`, '@lowint(x,0,1)(f(x))'],
  [raw`\overline{\int_{0}^{1}}f\,dg`, '@upint(g,0,1)(f)'],
  [raw`\inf_{\Delta}U\left(f,\Delta\right)`, '@infpartU(f,{Delta})'],
  [raw`\sup_{\Delta}\inf_{\zeta}R\left(f,\Delta,\zeta\right)`, '@suppart@choiceinf({zeta})R(f,{Delta},{zeta})'],
  [raw`\omega_{f}\left(\left[0,1\right]\right)`, '{omega}_(f)([0,1])'],
  [raw`V_{0}^{b}\left(f\right)`, 'V_0^(b)(f)'],
  [raw`P_{0}^{1}\left(f\right)`, 'P_0^(1)(f)'],
  [raw`N_{0}^{1}\left(f\right)`, 'N_0^(1)(f)'],
  [raw`\int_{0}^{1}\left|df\right|`, '@variation(f,0,1)'],
  [raw`\int_{0}^{2}x\,d\left\lfloor x\right\rfloor`, '@stieltjes(x,0,2)(x,floor(x))'],
  // ふつうの積分・ω や V のスライダーの文は変わらない
  [raw`\int_{0}^{1}x\,dx`, '@int(x,0,1)(x)'],
  [raw`\omega x+V`, '{omega}x+V'],
]) {
  check(latex, latexToText(latex).replace(/\s+/g, ''), text)
}

// 2. ⚙ は、計算エンジンがこの機能の絵を返した行だけ
const row = (feature: string) => ({ latex: 'x', scene: { feature } }) as unknown as Parameters<typeof hasFeature>[0]
check('⚙ の行', [hasFeature(row('darboux'), 'darboux'), hasFeature(row('riemann'), 'darboux')], [true, false])

// 3. サンプル: 動かせるスライダーがあり、名前に座標・媒介変数の文字を使わない
for (const s of Object.values(SAMPLES).flat()) {
  const names = s.items.map((i) => i.param).filter((n) => n !== undefined)
  check(s.label, [names.length > 0, names.some((n) => /^[wxyztr]$/.test(n))], [true, false])
}

if (failures > 0) throw new Error(`${failures} 件失敗`)
console.log('darbouxView.test.ts: ok')
