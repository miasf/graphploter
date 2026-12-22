// 欄「物理」（文書 23 の ST14。大分類「物理と応用」）: 力学と流体（ポテンシャル・流線・インボリュートの歯形）、
// 電磁気（双極子の等電位面・電位のラプラシアン）、光と波（干渉・回折）、量子と物性（ブロッホ球・軌道・トンネル・ファノ・グラフェン）、
// 統計力学（速さの分布）、相対論（フラムの放物面・回転するブラックホール）。題名は自分たちの言葉で（文書 23 の 2.5）
import type { SampleGroup } from '../samples'
import { FV17B_PHYSICS } from './fv17b.ts'
import { knob, hidden, RED, BLUE, ORANGE, GRAY, BLACK } from './live.ts'

const slider = (min: number, max: number, step?: number) => ({ slider: { min, max, ...(step ? { step } : {}), complex: false, stack: false } })

export const GROUP: SampleGroup = {
  field: '物理と応用',
  title: '物理',
  samples: [
    // ---- 力学と流体 ----
    {
      label: '円柱のまわりの流れの流線 ψ = C（Γ は循環）— 色の段の境目が流線。C を ▶ で動かすと赤い流線が順に移り、Γ を上げると円柱の上と下で流線の詰まり方が変わる',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 3 },
      play: 'C',
      items: [
        { latex: String.raw`\Gamma=2`, param: 'Gamma', options: slider(0, 8, 0.1) },
        { latex: String.raw`C=0.5`, param: 'C', options: slider(-2.5, 2.5, 0.05) },
        {
          latex: String.raw`z=y\left(1-\frac{1}{x^2+y^2}\right)+\frac{\Gamma}{2\pi}\ln\sqrt{x^2+y^2}`,
          options: { color: '#2d70b3', heightColor: 'viridis', bands: 16, opacity: 0.5 },
        },
        { latex: String.raw`y \left(1 - \frac{1}{x^2 + y^2}\right) + \frac{\Gamma}{2\pi}\ln\sqrt{x^2 + y^2} = C`, options: { color: '#c74440', lineWidth: 4 } },
        { latex: String.raw`x^2+y^2=1`, options: { color: '#000000', lineWidth: 2 } },
      ],
    },
    {
      label: '制限三体問題 — 質量比 0.8 : 0.2 の 2 つの星と一緒に回る座標で見たポテンシャル。高さの段で塗ると、2 つの星の間の鞍（L₁）・外側の鞍（L₂・L₃）と、正三角形の頂点の山（L₄・L₅）が見える',
      flat: true,
      view: { dims: 3, half: 2.2, xy: [-1.8, 1.8, -1.5, 1.5] },
      items: [
        {
          latex: String.raw`z = -\frac{0.8}{\sqrt{(x+0.2)^2+y^2}} - \frac{0.2}{\sqrt{(x-0.8)^2+y^2}} - \frac{1}{2}(x^2 + y^2)`,
          options: { color: '#6042a6', heightColor: 'viridis', bands: 24 },
        },
      ],
    },
    {
      label: '円のインボリュート — 円（灰色）に巻いた糸をぴんと張ったままほどく先端の跡。a を ▶ で動かすと糸（赤）がほどける。歯車の歯の形に使う曲線',
      openFolder: true,
      view: { dims: 3, half: 8 },
      play: 'a',
      items: [
        { latex: String.raw`a=3`, param: 'a', options: slider(0, 6.28, 0.01) },
        { latex: String.raw`(\cos t + t\sin t, \sin t - t\cos t, 0)`, options: { color: '#2d70b3', ranges: { t: ['0', String.raw`2\pi`] } } },
        { latex: String.raw`\left(\cos t,\sin t,0\right)`, options: { color: '#888888', ranges: { t: ['0', String.raw`2\pi`] } } },
        { latex: String.raw`\left(\cos a+ta\sin a,\sin a-ta\cos a,0\right)`, options: { color: '#c74440', lineWidth: 3, ranges: { t: ['0', '1'] } } },
      ],
    },
    // ---- 電磁気 ----
    {
      label: '2 つの点電荷 ±1（点）の電位の等電位面 — 電位 +c（青）は正の電荷を、−c（赤）は負の電荷を包む閉じた面で、x = 0 の平面について鏡写し。c を ▶ で下げると、電荷のまわりの小さな球がふくらみ、間の平面に向かってつぶれていく',
      openFolder: true,
      play: 'c',
      view: { dims: 3, half: 2.5 },
      items: [
        knob('c', 0.5, 0.2, 2, 0.01),
        { latex: String.raw`\frac{1}{\sqrt{(x-1)^2+y^2+z^2}} - \frac{1}{\sqrt{(x+1)^2+y^2+z^2}} = c`, options: { color: BLUE, opacity: 0.5 } },
        { latex: String.raw`\frac{1}{\sqrt{(x-1)^2+y^2+z^2}} - \frac{1}{\sqrt{(x+1)^2+y^2+z^2}} = -c`, options: { color: RED, opacity: 0.5 } },
        { latex: String.raw`\left(1,0,0\right),\left(-1,0,0\right)`, options: { color: BLACK, lineWidth: 6 } },
      ],
    },
    {
      label: '電位 1/√(r² + 0.1) のラプラシアン — 値は原点の近くにだけ集まった負の値（ポアソン方程式 ∇²φ = −ρ の、ならした点電荷の分布）',
      view: { dims: 3, half: 1.5 },
      items: [{ latex: String.raw`\nabla^2 \left(\frac{1}{\sqrt{x^2 + y^2 + z^2 + 0.1}}\right)`, options: { color: '#c74440' } }],
    },
    // ---- 光と波 ----
    {
      label: '2 つの波源（x = ±1）の干渉の強さ — 強め合う縞と打ち消し合う縞が、2 点を焦点とする双曲線に沿って並ぶ',
      flat: true,
      view: { dims: 3, half: 4 },
      items: [
        {
          latex: String.raw`z = \left(\cos\left(6\sqrt{(x-1)^2+y^2}\right) + \cos\left(6\sqrt{(x+1)^2+y^2}\right)\right)^2`,
          options: { color: '#2d70b3', heightColor: 'viridis' },
        },
        { latex: String.raw`\left(1,0\right),\left(-1,0\right)`, options: { color: '#c74440' } },
      ],
    },
    {
      label: '二重スリットの回折の強さ sinc²(0.8x) cos²(4x) — 細かい干渉の縞の高さを、1 つのスリットの回折の山 sinc²(0.8x)（灰色）が包む。光の粒は 1 つずつでたらめな所に当たるのに、▶ で数がたまると縞が現れる',
      flat: true,
      openFolder: true,
      playFrames: true,
      view: { dims: 3, half: 4, xy: [-4.5, 4.5, -2, 3] },
      items: [
        { latex: String.raw`f(x)=\operatorname{sinc}^2\left(0.8x\right)\cos^2\left(4x\right)\mathbf{1}_{\left[-4.5,4.5\right]}(x)`, options: hidden },
        { latex: String.raw`X\sim f`, options: { color: BLUE, view: { random: true, width: 0.1, n: 4000 } } },
        { latex: String.raw`y = \operatorname{sinc}^2(0.8 x) \cos^2(4 x)`, options: { color: RED } },
        { latex: String.raw`y=\operatorname{sinc}^2\left(0.8x\right)`, options: { color: GRAY, lineWidth: 1.5 } },
      ],
    },
    {
      label: '円い穴の回折像（エアリー円盤）(2J₁(r)/r)² — 中央の明るい円板のまわりに、暗い輪と薄い明るい輪がかわるがわる並ぶ（縦の表示範囲を ±0.02 に絞って、高さ 0.02 ほどの薄い輪まで色で見せる。中央は色の上限を超えて 1 色）',
      flat: true,
      view: { dims: 3, half: 0.02, xy: [-12, 12, -12, 12] },
      items: [
        {
          latex: String.raw`z = \left( \frac{2 J_1\left(\sqrt{x^2 + y^2}\right)}{\sqrt{x^2 + y^2}} \right)^2`,
          options: { color: '#fa7e19', heightColor: 'viridis' },
        },
      ],
    },
    // ---- 量子と物性 ----
    {
      label: 'ブロッホ球の上のスピンの歳差運動 — z 軸から a だけ傾いた向き（赤い矢印）が軸のまわりを回り、球（薄い灰色）の上に円を描く。小窓は、横から見た x 成分の時間の波。傾き a を大きくすると、円も波も大きくなる（▶ で時刻 s）',
      openFolder: true,
      play: 's',
      view: { dims: 3, half: 1.3 },
      items: [
        knob('s', 1, 0, 6.28, 0.02),
        knob('a', 0.6, 0.05, 1.57, 0.01),
        { latex: String.raw`(\sin a\cos t, \sin a\sin t, \cos a)`, options: { color: ORANGE, lineWidth: 3, ranges: { t: ['0', String.raw`2\pi`] } } },
        { latex: String.raw`x^2+y^2+z^2=1`, options: { color: GRAY, opacity: 0.2 } },
        { latex: String.raw`\left(0,0,t\right)`, options: { color: BLUE, ranges: { t: ['-1.2', '1.2'] } } },
        { latex: String.raw`\left(t\sin a\cos s,t\sin a\sin s,t\cos a\right)`, options: { color: RED, lineWidth: 5, ranges: { t: ['0', '1'] } } },
        { latex: String.raw`\left(\sin a\cos s,\sin a\sin s,\cos a\right)`, options: { color: RED, lineWidth: 8 } },
        { latex: String.raw`y=\sin a\cos x\left\{0\le x\le2\pi\right\}`, options: { color: ORANGE, place: 'pane', pane: { range: ['-0.4', '6.6', '-1.5', '1.5'] } } },
        { latex: String.raw`\left(s,\sin a\cos s\right)`, options: { color: RED, lineWidth: 5, place: 'pane' } },
      ],
    },
    {
      label: '2p_z 軌道の向きの形 r = cos²φ — z 軸に沿った 2 つのこぶで、xy 平面の向きでは 0（節）',
      view: { dims: 3, half: 1.1 },
      items: [{ latex: String.raw`r = \cos^2\phi`, options: { color: '#6042a6' } }],
    },
    {
      label: 'トンネル効果: 高さ 2 の障壁を通り抜ける確率（x がエネルギー）— 障壁より低いエネルギーでも 0 にならず、x が 2 に近づくと 1/3 まで上がる（両端の x = 0 と 2 は式の中に 0 の割り算があるので白い丸）',
      flat: true,
      view: { dims: 3, half: 1.2, xy: [-0.1, 2.3, -0.1, 0.45] },
      items: [{ latex: String.raw`y = \frac{1}{1 + \frac{4\sinh^2\left(2\sqrt{2 - x}\right)}{4 x (2 - x)}}`, options: { color: '#2d70b3' } }],
    },
    {
      label: 'ファノ共鳴の形 (1.5 + x)²/(1 + x²) — 山のすぐ左に値が 0 になる谷（点）があり、左右が対称でない',
      flat: true,
      view: { dims: 3, half: 4, xy: [-6, 6, -0.5, 4] },
      items: [
        { latex: String.raw`y = \frac{(1.5 + x)^2}{1 + x^2}`, options: { color: '#c74440' } },
        { latex: String.raw`\left(-1.5,0\right)`, options: { color: '#000000' } },
      ],
    },
    {
      label: 'グラフェンの電子のエネルギー帯 ±√(…)（下の帯は灰色）— 2 枚の面が六角形に並んだ点でだけ触れ、そこで円錐の形になる（ディラック錐）',
      view: { dims: 3, half: 3.2, xy: [-6, 6, -6, 6] },
      items: [
        {
          latex: String.raw`z = \sqrt{1 + 4\cos\left(\frac{\sqrt{3}}{2}x\right)\cos\left(\frac{y}{2}\right) + 4\cos^2\left(\frac{y}{2}\right)}`,
          options: { color: '#2d70b3', heightColor: 'viridis' },
        },
        {
          latex: String.raw`z=-\sqrt{1+4\cos\left(\frac{\sqrt{3}}{2}x\right)\cos\left(\frac{y}{2}\right)+4\cos^2\left(\frac{y}{2}\right)}`,
          options: { color: '#888888' },
        },
      ],
    },
    {
      label: 'メキシカンハットのポテンシャル (x² + y² − 1)² — 真ん中の山は対称だが不安定で、谷底の円（赤）のどこに落ちても同じ深さ（対称性の自発的な破れ）',
      view: { dims: 3, half: 1.3 },
      items: [
        { latex: String.raw`z = (x^2 + y^2 - 1)^2`, options: { color: '#2d70b3', heightColor: 'viridis', opacity: 0.7 } },
        { latex: String.raw`\left(\cos t,\sin t,0.02\right)`, options: { color: '#c74440', lineWidth: 5, ranges: { t: ['0', String.raw`2\pi`] } } },
      ],
    },
    {
      label: 'レナード＝ジョーンズのポテンシャル 4(1/x¹² − 1/x⁶) — 近いと急に反発し、x = 2^{1/6} で谷の底 −1（点）、遠くでは 0 へ。距離 a で手を離した 2 つの原子の間隔が、▶ で谷の中を行き来する（赤は横が間隔・縦が速さ）。a を大きくすると、伸びすぎてゆっくり戻る',
      flat: true,
      openFolder: true,
      playFrames: true,
      view: { dims: 3, half: 2, xy: [0, 3.6, -1.7, 1.7] },
      items: [
        knob('a', 1.6, 1.13, 2.5, 0.01),
        { latex: String.raw`\left(t,4\left(\frac{1}{t^{12}} - \frac{1}{t^6}\right)\right)`, options: { color: BLUE, ranges: { t: ['0.9', '6'] } } },
        { latex: String.raw`\left(2^{\frac{1}{6}},-1\right)`, options: { color: BLACK } },
        {
          latex: String.raw`q'=p,p'=24\left(\frac{2}{q^{13}}-\frac{1}{q^{7}}\right),q(0)=a,p(0)=0,0\le t\le12`,
          options: { color: RED, view: { watch: '((p^(2))/(2))+4(((1)/(q^(12)))-((1)/(q^(6))))', watchLatex: String.raw`\frac{p^2}{2}+4\left(\frac{1}{q^{12}}-\frac{1}{q^{6}}\right)` } },
        },
      ],
    },
    // ---- 統計力学 ----
    {
      label: 'マクスウェル・ボルツマンの速さの分布（T が温度）— T を上げると山が右へ寄って低く広がるが、下の面積はいつも 1',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 2, xy: [-0.3, 5, -0.2, 1] },
      items: [
        { latex: String.raw`T=1`, param: 'T', options: slider(0.2, 3, 0.05) },
        { latex: String.raw`y = 4\pi \left(\frac{1}{2\pi T}\right)^{3/2} x^2 e^{-x^2/(2T)}`, options: { color: '#c74440' } },
        { latex: String.raw`\int_0^{\infty}4\pi\left(\frac{1}{2\pi T}\right)^{3/2}x^2e^{-\frac{x^2}{2T}}dx` },
      ],
    },
    // ---- 相対論 ----
    {
      label: 'フラムの放物面 z = 2√(r − 1)（シュワルツシルト半径 1 の外の空間の曲がりを、次元を 1 つ落として描く）— 下に鏡写し（灰色）を足すと、r = 1 でつながる喉の形',
      view: { dims: 3, half: 5 },
      items: [
        { latex: String.raw`z = 2\sqrt{\sqrt{x^2 + y^2} - 1}`, options: { color: '#2d70b3', heightColor: 'viridis' } },
        { latex: String.raw`z=-2\sqrt{\sqrt{x^2+y^2}-1}`, options: { color: '#888888' } },
      ],
    },
    {
      label: '回転するブラックホール — エルゴ球 r = 1 + √(1 − a²cos²φ)（青）は、中の地平面 r = 1 + √(1 − a²)（橙）に両極で触れ、赤道では外へふくらむ。回る速さ a を ▶ で上げると、同じ球だった 2 つの面が離れていく',
      openFolder: true,
      play: 'a',
      view: { dims: 3, half: 2.2 },
      items: [
        knob('a', 0.9, 0.5, 0.99, 0.01),
        { latex: String.raw`r = 1 + \sqrt{1 - a^2 \cos^2\phi}`, options: { color: BLUE, opacity: 0.3 } },
        { latex: String.raw`x^2+y^2+z^2=\left(1+\sqrt{1-a^2}\right)^2`, options: { color: ORANGE } },
      ],
    },
    ...FV17B_PHYSICS,
  ],
}
