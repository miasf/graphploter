// 欄「結び目と絡み目」（文書 23 の ST12。大分類「幾何と位相」）: 閉じた空間曲線の結び目・絡み目と、比べるための端のある空間曲線。
// 前半の 7 個は欄「位相幾何」から移したもの（題名と設定はそのまま。文書 1 の U3・U4）。後半は文書 23 の ST12 で足した例。
// 管は \operatorname{tube}(γ, r)、絡み数は \operatorname{lk}(γ₁, γ₂)。曲線は t ∈ [0, 2π] で閉じる。題名は自分たちの言葉で（文書 23 の 2.5）
import type { SampleGroup, SampleItem } from '../samples'

const TWO_PI = ['0', '2\\pi'] as [string, string]

/** 曲線 γ(t) の LaTeX の組 */
const curve3 = (x: string, y: string, z: string) => `\\left(${x},${y},${z}\\right)`
/** 管の行。位相を調べる（閉じた曲線の管は χ = 0・縁 0 本）。2D 表示では結び目の図（芯の曲線の下を通る所を切る。U4） */
const tubeRow = (gamma: string, r: number, color: string): SampleItem => ({
  latex: `\\operatorname{tube}\\left(${gamma},${r}\\right)`,
  options: { color, topology: true, knotDiagram: true },
})
/** 絡み数の行（2 本の曲線を細い線で描く。管の中に隠れる） */
const lkRow = (a: string, b: string): SampleItem => ({
  latex: `\\operatorname{lk}\\left(${a},${b}\\right)`,
  options: { color: '#444444', lineWidth: 1, knotDiagram: true },
})
const integerSlider = (name: string, value: number, min: number, max: number): SampleItem => ({
  latex: `${name}=${value}`,
  param: name,
  options: { slider: { min, max, complex: false, stack: false, stepExpr: '1', step: 1 } },
})
/** 空間の曲線の行（太い線。2D 表示では結び目の図）。latex は一覧の式のまま書く */
const curveRow = (latex: string, color: string, t: [string, string] = TWO_PI): SampleItem => ({
  latex,
  options: { color, lineWidth: 4, knotDiagram: true, ranges: { t } },
})

const TREFOIL = curve3('\\sin t+2\\sin\\left(2t\\right)', '\\cos t-2\\cos\\left(2t\\right)', '-\\sin\\left(3t\\right)')
const FIGURE_EIGHT = curve3(
  '\\left(2+\\cos\\left(2t\\right)\\right)\\cos\\left(3t\\right)',
  '\\left(2+\\cos\\left(2t\\right)\\right)\\sin\\left(3t\\right)',
  '\\sin\\left(4t\\right)',
)
/** トーラス結び目 (p, q): トーラスの穴の周りを p 周、管の周りを q 周 */
const TORUS_KNOT = curve3(
  '\\left(2+\\cos\\left(qt\\right)\\right)\\cos\\left(pt\\right)',
  '\\left(2+\\cos\\left(qt\\right)\\right)\\sin\\left(pt\\right)',
  '-\\sin\\left(qt\\right)',
)
/** (2, 2k) トーラス絡み目の 2 つの成分（穴の周りを 1 周しながら管の周りを k 周する曲線と、管の周りに半周ずらしたもの）。絡み数は k */
const TORUS_LINK = [
  curve3('\\left(2+\\cos\\left(kt\\right)\\right)\\cos t', '\\left(2+\\cos\\left(kt\\right)\\right)\\sin t', '-\\sin\\left(kt\\right)'),
  curve3('\\left(2-\\cos\\left(kt\\right)\\right)\\cos t', '\\left(2-\\cos\\left(kt\\right)\\right)\\sin t', '\\sin\\left(kt\\right)'),
]
/** ホップ絡み目: xy 平面の単位円と、その中心を通る xz 平面の円を、全体で回したもの（x 軸の周りに 35°・y 軸の周りに 25°。
 * 2D 表示の結び目の図で、どの輪も真上から見て線にならないように。全体を回すので絡み数は変わらない。2026-12-10 の文書 1 の区切りで決めた） */
const HOPF = [
  curve3('0.906\\cos t', '0.242\\cos t+0.819\\sin t', '-0.346\\cos t+0.574\\sin t'),
  curve3('0.906+0.906\\cos t-0.423\\sin t', '0.242+0.242\\cos t+0.52\\sin t', '-0.346-0.346\\cos t-0.742\\sin t'),
]
/** ホワイトヘッド絡み目: 上下に波打つ円と、その円の中を上向き・下向きに 1 回ずつ通る 8 の字の輪（交差 5 個の交代図式） */
const WHITEHEAD = [
  curve3('1.2\\cos t', '1.2\\sin t', '0.6\\sin\\left(2t\\right)'),
  curve3('2\\cos t', '\\sin\\left(2t\\right)', '0.3\\sin t'),
]
/** ボロミアン環: 3 つの座標面の楕円（長い軸が x・y・z の順）を、ホップ絡み目と同じく全体で回したもの */
const BORROMEAN = [
  curve3('1.813\\cos t', '0.485\\cos t+0.819\\sin t', '-0.692\\cos t+0.574\\sin t'),
  curve3('0.423\\sin t', '1.638\\cos t-0.52\\sin t', '1.147\\cos t+0.742\\sin t'),
  curve3('0.845\\cos t+0.906\\sin t', '-1.04\\cos t+0.242\\sin t', '1.485\\cos t-0.346\\sin t'),
]

// ---- ST12 で足した例の曲線（一覧の式のまま） ----
const T23 = String.raw`((2+\cos(3t))\cos(2t),(2+\cos(3t))\sin(2t),\sin(3t))`
const T24 = [
  String.raw`((2+\cos(2t))\cos t,(2+\cos(2t))\sin t,\sin(2t))`,
  String.raw`((2+\cos(2t+\pi))\cos t,(2+\cos(2t+\pi))\sin t,\sin(2t+\pi))`,
]
const T33 = [
  String.raw`((2+\cos t)\cos t,(2+\cos t)\sin t,\sin t)`,
  String.raw`((2+\cos(t+2\pi/3))\cos t,(2+\cos(t+2\pi/3))\sin t,\sin(t+2\pi/3))`,
  String.raw`((2+\cos(t+4\pi/3))\cos t,(2+\cos(t+4\pi/3))\sin t,\sin(t+4\pi/3))`,
]
const HOPF_PLAIN = [String.raw`(\cos t,\sin t,0)`, String.raw`(1+\cos t,0,\sin t)`]
const APART = [String.raw`(\cos t,\sin t,0)`, String.raw`(3+\cos t,\sin t,0)`]
const ELLIPSES = [String.raw`(2\cos t,\sin t,0)`, String.raw`(0,2\cos t,\sin t)`, String.raw`(\sin t,0,2\cos t)`]
/** 楕円が囲む板（半透明の面）。u ∈ [0, 1] で中心から縁まで */
const ellipseDisk = (latex: string, color: string): SampleItem => ({
  latex,
  options: { color, opacity: 0.18, ranges: { u: ['0', '1'], v: TWO_PI } },
})

export const GROUP: SampleGroup = {
  field: '幾何と位相',
  title: '結び目と絡み目',
  samples: [
    // ---- 欄「位相幾何」から移した 7 個（題名と設定は変えない） ----
    {
      label: '三葉結び目（ほどけない輪。管で描く）',
      items: [tubeRow(TREFOIL, 0.3, '#c74440')],
      view: { dims: 3, half: 4 },
    },
    {
      label: '8 の字結び目',
      items: [tubeRow(FIGURE_EIGHT, 0.25, '#388c46')],
      view: { dims: 3, half: 4 },
    },
    {
      label: 'トーラス結び目 (p, q)（p, q が互いに素なら結び目。(2, 3) は三葉結び目）',
      openFolder: true,
      items: [integerSlider('p', 2, 1, 7), integerSlider('q', 3, 1, 9), tubeRow(TORUS_KNOT, 0.2, '#6042a6')],
      view: { dims: 3, half: 4 },
    },
    {
      label: 'ホップ絡み目（2 つの輪が 1 回からまる。絡み数 lk = 1）',
      items: [tubeRow(HOPF[0], 0.15, '#c74440'), tubeRow(HOPF[1], 0.15, '#2d70b3'), lkRow(HOPF[0], HOPF[1])],
      view: { dims: 3, half: 2.5 },
    },
    {
      label: '(2, 2k) トーラス絡み目（絡み数 lk = k。k を変える）',
      openFolder: true,
      items: [
        integerSlider('k', 2, 1, 5),
        tubeRow(TORUS_LINK[0], 0.15, '#c74440'),
        tubeRow(TORUS_LINK[1], 0.15, '#2d70b3'),
        lkRow(TORUS_LINK[0], TORUS_LINK[1]),
      ],
      view: { dims: 3, half: 4 },
    },
    {
      label: 'ホワイトヘッド絡み目（絡み数 lk = 0 なのに、ほどけない）',
      items: [tubeRow(WHITEHEAD[0], 0.12, '#c74440'), tubeRow(WHITEHEAD[1], 0.12, '#2d70b3'), lkRow(WHITEHEAD[0], WHITEHEAD[1])],
      view: { dims: 3, half: 2.5 },
    },
    {
      label: 'ボロミアン環（どの 2 本も lk = 0 で、1 本を外すと残りはほどける。3 本ではほどけない）',
      items: [
        tubeRow(BORROMEAN[0], 0.15, '#c74440'),
        tubeRow(BORROMEAN[1], 0.15, '#2d70b3'),
        tubeRow(BORROMEAN[2], 0.15, '#388c46'),
        lkRow(BORROMEAN[0], BORROMEAN[1]),
        lkRow(BORROMEAN[1], BORROMEAN[2]),
        lkRow(BORROMEAN[0], BORROMEAN[2]),
      ],
      view: { dims: 3, half: 2.5 },
    },

    // ---- 文書 23 の ST12 で足した例 ----
    {
      label: 'トーラスの面に乗せた三葉結び目 ((2 + cos 3t) cos 2t, (2 + cos 3t) sin 2t, sin 3t)（穴の周りを 2 周する間に、管の周りを 3 周）',
      view: { dims: 3, half: 3.5 },
      items: [
        {
          latex: String.raw`\left(\left(2+\cos v\right)\cos u,\left(2+\cos v\right)\sin u,\sin v\right)`,
          options: { color: '#888888', opacity: 0.2, ranges: { u: TWO_PI, v: TWO_PI } },
        },
        curveRow(T23, '#c74440'),
      ],
    },
    {
      label: 'T(2, 4) の絡み目を真上から見る（2D。2 本の輪の影が 4 か所で交わる。絡み数 lk = −2）',
      flat: true,
      view: { dims: 3, half: 3.5 },
      items: [curveRow(T24[0], '#c74440'), curveRow(T24[1], '#2d70b3'), lkRow(T24[0], T24[1])],
    },
    {
      label: 'T(3, 3) の絡み目 — 3 本の輪のどの 2 本も 1 回からまる（lk = −1 が 3 組）',
      view: { dims: 3, half: 3.5 },
      items: [
        curveRow(T33[0], '#c74440'),
        curveRow(T33[1], '#2d70b3'),
        curveRow(T33[2], '#388c46'),
        lkRow(T33[0], T33[1]),
        lkRow(T33[1], T33[2]),
        lkRow(T33[0], T33[2]),
      ],
    },
    {
      label: 'いちばん素直なホップ絡み目 (cos t, sin t, 0) と (1 + cos t, 0, sin t)（直交する 2 つの円が、たがいの中心を通る。lk = −1）',
      view: { dims: 3, half: 2.2 },
      items: [curveRow(HOPF_PLAIN[0], '#c74440'), curveRow(HOPF_PLAIN[1], '#2d70b3'), lkRow(HOPF_PLAIN[0], HOPF_PLAIN[1])],
    },
    {
      label: '離れた 2 つの円 (cos t, sin t, 0) と (3 + cos t, sin t, 0)（からまない組。lk = 0 で、そのまま引き離せる）',
      view: { dims: 3, half: 4.5 },
      items: [curveRow(APART[0], '#c74440'), curveRow(APART[1], '#2d70b3'), lkRow(APART[0], APART[1])],
    },
    {
      label: 'ボロミアン環を座標面の楕円 3 つで（どの楕円も、隣の楕円が囲む板を逆向きに 2 回突き抜ける。lk = 0 が 3 組）',
      view: { dims: 3, half: 2.5 },
      items: [
        curveRow(ELLIPSES[0], '#c74440'),
        curveRow(ELLIPSES[1], '#2d70b3'),
        curveRow(ELLIPSES[2], '#388c46'),
        ellipseDisk(String.raw`\left(2u\cos v,u\sin v,0\right)`, '#c74440'),
        ellipseDisk(String.raw`\left(0,2u\cos v,u\sin v\right)`, '#2d70b3'),
        ellipseDisk(String.raw`\left(u\sin v,0,2u\cos v\right)`, '#388c46'),
        lkRow(ELLIPSES[0], ELLIPSES[1]),
        lkRow(ELLIPSES[1], ELLIPSES[2]),
        lkRow(ELLIPSES[0], ELLIPSES[2]),
      ],
    },
    {
      // a = 0 では x, y が t の偶関数なので、t と −t の点（z が等しい t = kπ/7）が重なる
      label: 'リサージュ結び目の位相 a を動かす (cos 3t, cos(5t + a), cos(7t + 0.2))（a = 0 では自分と交わる。a を ▶ でずらすと交わりが解ける）',
      play: 'a',
      openFolder: true,
      view: { dims: 3, half: 1.5 },
      items: [
        { latex: String.raw`a=0`, param: 'a', options: { slider: { min: 0, max: 3.1416, complex: false, stack: false } } },
        curveRow(String.raw`(\cos(3t),\cos(5t+a),\cos(7t+0.2))`, '#6042a6'),
      ],
    },
    {
      label: 'ねじれ三次曲線 (t, t², t³)（端のある曲線。どの 4 点も 1 つの平面に乗らない。灰色の影は放物線・3 次曲線・尖った曲線）',
      view: { dims: 3, half: 3.5 },
      items: [
        curveRow(String.raw`(t,t^2,t^3)`, '#c74440', ['-1.5', '1.5']),
        { latex: String.raw`\left(t,t^2,-3.5\right)`, options: { color: '#888888', lineWidth: 2, ranges: { t: ['-1.5', '1.5'] } } },
        { latex: String.raw`\left(t,-1,t^3\right)`, options: { color: '#888888', lineWidth: 2, ranges: { t: ['-1.5', '1.5'] } } },
        { latex: String.raw`\left(-3.5,t^2,t^3\right)`, options: { color: '#888888', lineWidth: 2, ranges: { t: ['-1.5', '1.5'] } } },
      ],
    },
    {
      label: '円錐のらせん (t cos t / 4, t sin t / 4, t)（半径が高さに比例して広がる。原点を通って、上下 2 つの円錐の面に巻きつく）',
      view: { dims: 3, half: 10 },
      items: [
        curveRow(String.raw`(t\cos t/4,t\sin t/4,t)`, '#2d70b3', ['-3\\pi', '3\\pi']),
        { latex: String.raw`x^2+y^2=\frac{z^2}{16}`, options: { color: '#888888', opacity: 0.2 } },
      ],
    },
  ],
}
