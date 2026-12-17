// 欄「名前のある曲線（媒介変数・極）」（文書 23 の ST6）。媒介変数 t で書く名前のある平面曲線（転がり・渦巻き・リサジュー・バラなど）と、y = f(x) の形のもの。
// t の範囲は、1 周で閉じるもの・何周かして閉じるもの・無限に続く渦を見せるものを、絵で見て決めた。
import type { SampleGroup } from '../samples'

const slider = (min: number, max: number) => ({ slider: { min, max, complex: false, stack: false } })
const tRange = (a: string, b: string) => ({ ranges: { t: [a, b] as [string, string] } })

export const GROUP: SampleGroup = {
  field: 'グラフと座標',
  title: '名前のある曲線（媒介変数・極）',
  samples: [
    {
      label: 'デルトイド (2cos t + cos 2t, 2sin t − sin 2t)（3 つの尖りをもつ三角形）',
      flat: true,
      view: { dims: 3, half: 4 },
      items: [{ latex: String.raw`(2\cos t+\cos(2t),2\sin t-\sin(2t))`, options: tRange('0', String.raw`2\pi`) }],
    },
    {
      label: 'サイクロイドの仲間 (t − k sin t, 1 − k cos t)（k = 1 で尖り、k > 1 で輪ができる）',
      flat: true,
      view: { dims: 3, half: 7 },
      items: [
        { latex: 'k=1', param: 'k', options: slider(0.2, 2) },
        { latex: String.raw`(t-k\sin t,1-k\cos t)`, options: tRange(String.raw`-\pi`, String.raw`4\pi`) },
      ],
    },
    {
      label: 'ネフロイド (3cos t − cos 3t, 3sin t − sin 3t)（2 つの尖りの腎臓形）',
      flat: true,
      view: { dims: 3, half: 5 },
      items: [{ latex: String.raw`(3\cos t-\cos(3t),3\sin t-\sin(3t))`, options: tRange('0', String.raw`2\pi`) }],
    },
    {
      label: 'ハイポトロコイド（スピログラフ。3 周してやっと閉じる）',
      flat: true,
      view: { dims: 3, half: 10 },
      items: [{ latex: String.raw`(5\cos t+4\cos(5t/3),5\sin t-4\sin(5t/3))`, options: tRange('0', String.raw`6\pi`) }],
    },
    {
      label: 'エピトロコイド（2 周して閉じる、輪のある花形）',
      flat: true,
      view: { dims: 3, half: 10 },
      items: [{ latex: String.raw`(7\cos t-3\cos(7t/2),7\sin t-3\sin(7t/2))`, options: tRange('0', String.raw`4\pi`) }],
    },
    {
      label: 'アルキメデスの螺旋 r = θ（巻きの間隔がいつも 2π）',
      flat: true,
      view: { dims: 3, half: 25 },
      items: [{ latex: String.raw`(t\cos t,t\sin t)`, options: tRange('0', String.raw`8\pi`) }],
    },
    {
      label: '対数螺旋 r = e^(0.12θ)（一周ごとに同じ比で広がり、原点には着かない）',
      flat: true,
      view: { dims: 3, half: 10 },
      items: [{ latex: String.raw`(e^{0.12t}\cos t,e^{0.12t}\sin t)`, options: tRange(String.raw`-8\pi`, String.raw`4\pi`) }],
    },
    {
      label: 'フェルマーの螺旋 r = √θ（原点を通る 2 本の腕）',
      flat: true,
      view: { dims: 3, half: 8 },
      items: [
        { latex: String.raw`(\sqrt t\cos t,\sqrt t\sin t)`, options: tRange('0', String.raw`16\pi`) },
        { latex: String.raw`(-\sqrt t\cos t,-\sqrt t\sin t)`, options: tRange('0', String.raw`16\pi`) },
      ],
    },
    {
      label: '双曲螺旋 r = 1/θ（原点へ巻き込み、y = 1 に近づく）',
      flat: true,
      view: { dims: 3, half: 5 },
      items: [{ latex: String.raw`(\cos t/t,\sin t/t)`, options: tRange('0.03', String.raw`30\pi`) }],
    },
    {
      label: 'リチュース r = 1/√θ（原点のまわりに密に巻く）',
      flat: true,
      view: { dims: 3, half: 5 },
      items: [{ latex: String.raw`(\cos t/\sqrt t,\sin t/\sqrt t)`, options: tRange('0.02', String.raw`30\pi`) }],
    },
    {
      label: '円のインボリュート（円に巻いた糸をほどく先端の跡）',
      flat: true,
      view: { dims: 3, half: 14 },
      items: [{ latex: String.raw`(\cos t+t\sin t,\sin t-t\cos t)`, options: tRange('0', String.raw`4\pi`) }],
    },
    {
      label: 'トラクトリックス（(0, 1) から出て x 軸に近づく曳航曲線）',
      flat: true,
      view: { dims: 3, half: 6 },
      items: [{ latex: String.raw`(t-\tanh t,1/\cosh t)`, options: tRange('-6', '6') }],
    },
    {
      label: 'コクレオイド（t = 0 は定義できないが、極限は (1, 0)）',
      flat: true,
      view: { dims: 3, half: 1.5 },
      items: [
        { latex: String.raw`(\sin t\cos t/t,\sin^2 t/t)`, options: tRange(String.raw`-6\pi`, String.raw`6\pi`) },
        { latex: '(1,0)' },
      ],
    },
    {
      label: 'リサジュー図形 3:4（位相 a で交わり方が変わる）',
      flat: true,
      view: { dims: 3, half: 1.5 },
      items: [
        { latex: 'a=0', param: 'a', options: slider(0, 6.3) },
        { latex: String.raw`(\sin(3t+a),\sin(4t))`, options: tRange('0', String.raw`2\pi`) },
      ],
    },
    {
      label: '8 枚のバラ r = cos 4θ（k が偶数の r = cos kθ は 2k 枚の花びら）',
      flat: true,
      view: { dims: 3, half: 1.5 },
      items: [{ latex: String.raw`(\cos(4t)\cos t,\cos(4t)\sin t)`, options: tRange('0', String.raw`2\pi`) }],
    },
    {
      label: '蝶の曲線（24π まで回すと羽の重なりが現れる）',
      flat: true,
      view: { dims: 3, half: 5 },
      items: [
        {
          latex: String.raw`(\sin t(e^{\cos t}-2\cos(4t)-\sin^5(t/12)),\cos t(e^{\cos t}-2\cos(4t)-\sin^5(t/12)))`,
          options: tRange('0', String.raw`24\pi`),
        },
      ],
    },
    {
      label: 'クロソイド（コルニュの螺旋。両端は (±1/2, ±1/2) に巻き込む）',
      flat: true,
      view: { dims: 3, half: 1 },
      items: [
        {
          latex: String.raw`(\int_0^t\cos(\pi u^2/2)\,du,\int_0^t\sin(\pi u^2/2)\,du)`,
          options: tRange('-5', '5'),
        },
      ],
    },
    {
      label: '懸垂線 y = cosh x（吊るした鎖の形。頂点は (0, 1)）',
      flat: true,
      view: { dims: 3, half: 5 },
      items: [{ latex: String.raw`y=\cosh x` }],
    },
    {
      label: 'アニェージの曲線の仲間 y = a³/(x²+a²)（a で山の高さと幅が変わる）',
      flat: true,
      view: { dims: 3, half: 5 },
      items: [
        { latex: 'a=1', param: 'a', options: slider(0.2, 3) },
        { latex: String.raw`y=a^3/(x^2+a^2)` },
      ],
    },
    {
      label: 'ランジュバン関数 y = coth x − 1/x（原点は穴。両側で ±1 に近づく）',
      flat: true,
      view: { dims: 3, half: 5 },
      items: [{ latex: String.raw`y=\cosh x/\sinh x-1/x` }],
    },
    {
      label: 'フリースのネフロイド（2 周分たどる、ふくらんだ輪の曲線）',
      flat: true,
      view: { dims: 3, half: 4 },
      items: [{ latex: String.raw`((1+2\sin(t/2))\cos t,(1+2\sin(t/2))\sin t)`, options: tRange('0', String.raw`4\pi`) }],
    },
    {
      label: 'クワドラトリクス y = x cos(πx/2)/sin(πx/2)（円の面積に使われた曲線）',
      flat: true,
      view: { dims: 3, half: 5 },
      items: [{ latex: String.raw`y=x\cos(\pi x/2)/\sin(\pi x/2)` }],
    },
    {
      label: 'タルボットの曲線（左右に尖りと小さな輪をもつ魚の形）',
      flat: true,
      view: { dims: 3, half: 4 },
      items: [{ latex: String.raw`((4+3\sin^2 t)\cos t/2,(-2+3\sin^2 t)\sin t)`, options: tRange('0', String.raw`2\pi`) }],
    },
    {
      label: 'ワットの曲線（2 つの符号の根を別の行で描く。8 の字と円弧）',
      flat: true,
      view: { dims: 3, half: 3 },
      items: [
        {
          latex: String.raw`(\sqrt{4-(\sin t+\sqrt{1.96-\cos^2 t})^2}\cos t,\sqrt{4-(\sin t+\sqrt{1.96-\cos^2 t})^2}\sin t)`,
          options: tRange('0', String.raw`2\pi`),
        },
        {
          latex: String.raw`(\sqrt{4-(\sin t-\sqrt{1.96-\cos^2 t})^2}\cos t,\sqrt{4-(\sin t-\sqrt{1.96-\cos^2 t})^2}\sin t)`,
          options: tRange('0', String.raw`2\pi`),
        },
      ],
    },
  ],
}
