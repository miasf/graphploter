// 短い名前の行と、定義だけの行の対のサンプル（文書 33 の TS6）。欄の題名（samples.ts の SAMPLE_GROUPS の title）ごとに書くと、その欄の終わりに足される。
// 赤が短い名前、青が対の表（views/definitionPairs.ts）の「定義を開く」で開いた式。線どうしの上下は計算の終わった順で変わるので、
// 開いた式は、いつも線より上に出る点（玉）で重ねる（当てはめの線は機能の絵で、いつも上なので、太い線を下に敷く）。動かしても重なったまま
import { openDefinition, sheetOf } from '../../views/definitionPairs.ts'
import type { ViewSamples } from './index.ts'

const BLUE = '#2d70b3'
const RED = '#c74440'
const GRAY = '#888888'
const BLACK = '#000000'
const R = String.raw

const slider = (min: number, max: number, step?: number) => ({ slider: { min, max, complex: false, stack: false, ...(step ? { step, stepExpr: String(step) } : {}) } })

const WIDE = { color: BLUE, lineWidth: 8 }
const THIN = { color: RED, lineWidth: 2.5 }
const BEADS = { color: BLUE }
/** 関数 `name` の −half 〜 half の値を、0.25 おきの点で（つかむ点 P と重ならないように、1/8 ずらす） */
const beads = (name: string, half: number) => R`\left\{\left(\frac{2k+1}{8},${name}\left(\frac{2k+1}{8}\right)\right)\mid k\in\left\{${-4 * half},\dots,${4 * half}\right\}\right\}`

/** 短い行 `latex` を開いた行（足す行は、図を出さない） */
function opened(latex: string, rows: readonly string[]) {
  const got = openDefinition(latex, sheetOf(rows))
  if (!got || 'problem' in got) throw new Error(`開けない: ${latex}`)
  return { added: got.rows.map((row) => ({ latex: row, options: { visible: false } })), latex: got.latex }
}

const POINTS = R`P=\left[\left(-3,-1\right),\left(a,b\right),\left(1,0\right),\left(3,1\right)\right]`
const through = opened(R`g\left(x\right)=\operatorname{interp}\left(P\right)`, [POINTS, 'a=-1', 'b=2'])
const least = opened(R`y=\operatorname{fit}\left(P,mx+c\right)`, [POINTS, 'a=-1', 'b=2'])
const WAVE = R`f\left(x\right)=\sin x+\frac{\cos2x}{3}`
const near = opened(R`g\left(x\right)=\operatorname{taylor}\left(f,x,a,N\right)`, [WAVE, 'a=0.8', 'N=4'])
const VALLEY = R`f\left(x,y\right)=\frac{x^2}{4}+y^2`
const steps = opened(R`\operatorname{descent}\left(f,\left(a,b\right),h,20\right)`, [VALLEY, 'a=-4', 'b=2.5', 'h=0.4'])

export const SAMPLES: ViewSamples = {
  '数値計算と信号': [
    {
      label: '短い名前と、教科書の定義が重なる — 細い赤は interp(P)（4 点を全部通る）と fit(P, mx+c)（ずれがいちばん小さい直線）、青い玉と太い青の線は、定義だけで書いた式。黒い点をつかんで動かしても離れない',
      flat: true,
      playFrames: false,
      view: { dims: 3, half: 4, xy: [-5, 5, -3, 4] },
      items: [
        { latex: 'a=-1', param: 'a', options: slider(-2.5, 0.5) },
        { latex: 'b=2', param: 'b', options: slider(-2, 3) },
        { latex: POINTS, options: { visible: false } },
        ...through.added,
        { latex: through.latex, options: { visible: false } },
        { latex: beads('g', 5), options: BEADS },
        { latex: R`y=\operatorname{interp}\left(P\right)`, options: THIN },
        { latex: least.latex, options: WIDE },
        { latex: R`y=\operatorname{fit}\left(P,mx+c\right)`, options: THIN },
        { latex: 'P', options: { color: GRAY } },
        { latex: R`\left(a,b\right)`, options: { color: BLACK } },
      ],
    },
    {
      label: '下り坂を 20 歩 — 青の道は descent、赤い点は p から勾配の h 倍を引くことを定義どおりにくり返した列。出発点をつかむか h を動かすと、2 つがいっしょに変わる（h が 1 を超えると谷から飛び出す）',
      flat: true,
      play: 'h',
      view: { dims: 3, half: 4, xy: [-5, 5, -3, 3.5] },
      items: [
        { latex: 'a=-4', param: 'a', options: slider(-4.5, 4.5) },
        { latex: 'b=2.5', param: 'b', options: slider(-2.5, 3) },
        { latex: 'h=0.4', param: 'h', options: slider(0.05, 1.05, 0.05) },
        { latex: VALLEY, options: { visible: false } },
        { latex: R`\operatorname{descent}\left(f,\left(a,b\right),h,20\right)`, options: { color: BLUE, view: { numbers: false } } },
        ...steps.added,
        { latex: steps.latex, options: { color: RED } },
        { latex: R`\left(a,b\right)`, options: { color: BLACK } },
      ],
    },
  ],
  '関数・Σ': [
    {
      label: '何回も微分した値だけで、曲線をまねる — 細い赤は taylor(f, x, a, N)、青い玉は、k 回微分した値 f⁽ᵏ⁾(a) を k! で割って足す定義の Σ の値。a を動かすとまねる場所が、N を増やすとまねる幅が変わる',
      flat: true,
      play: 'a',
      view: { dims: 3, half: 4, xy: [-6, 6, -3, 3] },
      items: [
        { latex: 'a=0.8', param: 'a', options: slider(-4, 4) },
        { latex: 'N=4', param: 'N', options: slider(0, 9, 1) },
        { latex: WAVE, options: { color: GRAY } },
        ...near.added,
        { latex: near.latex, options: { visible: false } },
        { latex: beads('g', 6), options: BEADS },
        { latex: R`y=\operatorname{taylor}\left(f,x,a,N\right)`, options: THIN },
        { latex: R`\left(a,f\left(a\right)\right)`, options: { color: BLACK } },
      ],
    },
  ],
}
