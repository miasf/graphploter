// 名前の自由な系のサンプル（文書 25 の FV7）。欄の題名（samples.ts の SAMPLE_GROUPS の title）ごとに書くと、その欄の終わりに足される。
// 例: '物理': [{ label: '…', items: [{ latex: String.raw`…` }] }]。1 つ 3 秒以内・題名は自分たちの言葉で
// ⚙ の式の欄は、計算エンジンの文（axes・watch）と、欄に出す LaTeX（axesLatex・watchLatex）の両方を書く（views/StatesSettings.svelte）
import type { ViewSamples } from './index.ts'

const slider = (min: number, max: number, step: number) => ({ slider: { min, max, step, complex: false, stack: false } })

export const SAMPLES: ViewSamples = {
  物理: [
    {
      label: 'エネルギーの式 H(q, p) から動かす振り子 — H を位置 q と勢い p で微分すると動きが決まる。H のグラフは平らなまま（H を自分の式に替えて試せる。初めの点もつかめる）',
      flat: true,
      view: { dims: 3, half: 4, xy: [-4, 4, -3, 3] },
      items: [
        { latex: String.raw`H(q,p)=\frac{p^2}{2}-\cos q`, options: { visible: false } },
        { latex: String.raw`q'=\frac{\partial H}{\partial p},p'=-\frac{\partial H}{\partial q},q(0)=2,p(0)=0`, options: { color: '#2d70b3' } },
      ],
    },
    {
      label: '回り合う 2 つの星 — 引き合う力だけを書いた系。大きい星 m = 3 と小さい星 1 が、重心のまわりを同じ周期で回る（m のスライダーを動かすと、軌道の形が変わる）',
      flat: true,
      view: { dims: 3, half: 4 },
      items: [
        { latex: 'm=3', param: 'm', options: slider(0.5, 6, 0.1) },
        {
          latex: String.raw`a''=\frac{c-a}{\left(\left(a-c\right)^2+\left(b-d\right)^2\right)^{3/2}},b''=\frac{d-b}{\left(\left(a-c\right)^2+\left(b-d\right)^2\right)^{3/2}},c''=\frac{m\left(a-c\right)}{\left(\left(a-c\right)^2+\left(b-d\right)^2\right)^{3/2}},d''=\frac{m\left(b-d\right)}{\left(\left(a-c\right)^2+\left(b-d\right)^2\right)^{3/2}},a(0)=\frac{1.5}{m},b(0)=0,c(0)=-1.5,d(0)=0,a'(0)=0,b'(0)=\frac{0.9}{m},c'(0)=0,d'(0)=-0.9`,
          options: { color: '#c74440', view: { axes: 'a,b;c,d', axesLatex: 'a,b;c,d', watch: "ma'+c'", watchLatex: "ma'+c'" } },
        },
      ],
    },
  ],
  '金融・生物・音・暗号': [
    {
      label: '感染の広がり S・I・R — うつる速さ β と治る速さ γ で、感染している人 I の山の高さと時期が変わる。3 つの和は変わらない',
      flat: true,
      view: { dims: 3, half: 1, xy: [-0.1, 1.1, -0.1, 0.8] },
      items: [
        { latex: String.raw`\beta=0.5`, param: 'beta', options: slider(0.05, 1.5, 0.01) },
        { latex: String.raw`\gamma=0.1`, param: 'gamma', options: slider(0.02, 0.5, 0.01) },
        {
          latex: String.raw`S'=-\beta SI,I'=\beta SI-\gamma I,R'=\gamma I,S(0)=0.99,I(0)=0.01,R(0)=0,0\le t\le80`,
          options: { color: '#388c46', view: { watch: 'S+I+R', watchLatex: 'S+I+R' } },
        },
      ],
    },
    {
      label: '頭打ちになる増え方 — 初めは倍々に増え、上限 K の半分を過ぎると鈍る（初めの点をつかんで動かせる。縦は 1000 まであるので、縦の倍率を 0.013 にしてある）',
      flat: true,
      view: { dims: 3, half: 10, xy: [-1, 15, -60, 1160] },
      aspect: 0.013,
      items: [
        { latex: 'a=0.8', param: 'a', options: slider(0.1, 2, 0.05) },
        { latex: 'K=1000', param: 'K', options: slider(200, 1100, 10) },
        { latex: String.raw`P'=aP\left(1-\frac{P}{K}\right),P(0)=20,0\le t\le15`, options: { color: '#2d70b3' } },
        { latex: 'y=K', options: { color: '#c74440' } },
      ],
    },
  ],
  数値計算と信号: [
    {
      label: '刻みの粗い計算を比べる — ばねの動き q″ = −q を h = 0.1 で解く。オイラーは外へ広がり、半陰的オイラーは輪のそばを行き来する（式も見張る量も自分のものに替えて試せる）',
      flat: true,
      view: { dims: 3, half: 5 },
      items: [
        { latex: 'h=0.1', param: 'h', options: slider(0.01, 0.5, 0.01) },
        {
          latex: String.raw`q'=p,p'=-q,q(0)=1,p(0)=0`,
          options: { color: '#6042a6', view: { euler: true, symplectic: true, h: 'h', watch: '((p^(2)+q^(2))/(2))', watchLatex: String.raw`\frac{p^2+q^2}{2}` } },
        },
      ],
    },
    {
      label: '刻みを大きくすると暴れるオイラー法 — 番号 i の成分は e^{−it} で 0 へ近づくのに、h i > 2 になった番号から、1 歩ごとに符号を変えて大きくなる（h を 0.5 の前後で動かす）',
      flat: true,
      view: { dims: 3, half: 3, xy: [-0.4, 6.4, -3, 3] },
      items: [
        { latex: 'n=4', param: 'n', options: slider(1, 8, 1) },
        { latex: 'h=0.53', param: 'h', options: slider(0.05, 0.6, 0.01) },
        { latex: String.raw`\dot x_i=-i\,x_i,\quad 0\le t\le6`, options: { color: '#2d70b3', view: { euler: true, h: 'h' } } },
        { latex: String.raw`x_i(0)=1,\quad i=1,\ldots,n` },
      ],
    },
  ],
  常微分方程式: [
    {
      label: '順に進む反応 A → B → C — 途中の物質 B の濃さは、いったん増えてから減る。k と m のどちらが大きいかで、山の高さが変わる',
      flat: true,
      view: { dims: 3, half: 1, xy: [-0.1, 1.1, -0.1, 1] },
      items: [
        { latex: 'k=1', param: 'k', options: slider(0.1, 3, 0.1) },
        { latex: 'm=0.3', param: 'm', options: slider(0.1, 3, 0.1) },
        {
          latex: String.raw`A'=-kA,B'=kA-mB,C'=mB,A(0)=1,B(0)=0,C(0)=0`,
          options: { color: '#fa7e19', view: { watch: 'A+B+C', watchLatex: 'A+B+C' } },
        },
      ],
    },
    {
      label: '端を止めたばねの列 — n 個のおもりが、両隣との差に引かれて動く。初めの形が sin なら、形を保ったまま、どれも同じ周期で揺れる（k を変えると、山の数と周期が変わる）',
      flat: true,
      view: { dims: 3, half: 5, xy: [-0.8, 20.8, -1.6, 1.6] },
      aspect: 5,
      items: [
        { latex: 'n=6', param: 'n', options: slider(1, 20, 1) },
        { latex: 'k=1', param: 'k', options: slider(1, 6, 1) },
        { latex: 'x_0=x_{n+1}=0' },
        { latex: String.raw`\ddot x_i=x_{i+1}-2x_i+x_{i-1},\quad 0\le t\le20`, options: { color: '#6042a6' } },
        { latex: String.raw`x_i(0)=\sin\frac{k\pi i}{n+1}` },
        { latex: String.raw`\dot x_i(0)=0` },
      ],
    },
    {
      label: '輪につないだ連立 — 隣どうしの差で動き、端の番号は反対側の端につながる。1 つ目だけ 1 で始めても、2 乗の和（赤の線）はずっと 1 のまま',
      flat: true,
      view: { dims: 3, half: 5, xy: [-0.4, 10.4, -1.1, 1.3] },
      aspect: 3,
      items: [
        { latex: 'n=5', param: 'n', options: slider(2, 12, 1) },
        { latex: String.raw`\dot x_i=x_{i+1}-x_{i-1},\quad i=1,\ldots,n,\quad 0\le t\le10`, options: { color: '#388c46' } },
        { latex: String.raw`x_0=x_n,\ x_{n+1}=x_1` },
        { latex: 'x(0)=e_1' },
        { latex: String.raw`\sum_{i=1}^nx_i(t)^2`, options: { color: '#c74440' } },
      ],
    },
  ],
}
