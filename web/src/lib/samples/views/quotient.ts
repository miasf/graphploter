// 商と数の集合のサンプル（群で割った商は文書 27 の NQ2、同一視で割った商は NQ3、点をつまむ・平らな距離・商の上の直線は NQ4、伸ばした集合・有理数の像・詰まった商は NQ5、比べるための 8 つは NQ6）。欄の題名（samples.ts の SAMPLE_GROUPS の title）ごとに書くと、その欄の終わりに足される
import type { ViewSamples } from './index.ts'

const slider = (min: number, max: number, step = 0.01) => ({
  slider: { min, max, complex: false, stack: false, step, stepExpr: String(step) },
})

const RED = '#c74440'
const BLUE = '#2d70b3'
const GREEN = '#388c46'
const PURPLE = '#6042a6'
const ORANGE = '#fa7e19'

export const SAMPLES: ViewSamples = {
  '位相幾何': [
    {
      label: '数直線を長さ L で割ると円 — 区間 [0, L) が丸まって、両端が 1 点になる（▶。L で周の長さが変わる。赤は a と a + L の類）',
      flat: true,
      view: { dims: 3, half: 4, xy: [-1.4, 5.4, -2.2, 2.2] },
      items: [
        { latex: 'L=5', param: 'L', options: slider(1, 10, 0.1) },
        { latex: 'a=1', param: 'a', options: slider(-10, 10, 0.1) },
        { latex: String.raw`\mathbb{R}/L\mathbb{Z}`, options: { color: BLUE, lineWidth: 4 } },
        { latex: String.raw`\left[a\right]_{\mathbb{R}/L\mathbb{Z}}`, options: { color: RED } },
      ],
    },
    {
      label: '平面を格子で割るとトーラス — 正方形の同じ色の辺が貼り合わさる（▶。辺の上の点は、貼る前は 2 か所に見える）',
      view: { dims: 3, half: 3.2 },
      items: [
        { latex: 'b=0.3', param: 'b', options: slider(0, 1) },
        { latex: String.raw`\mathbb{R}^2/\mathbb{Z}^2`, options: { color: PURPLE } },
        { latex: String.raw`\left[\left(0,b\right)\right]_{\mathbb{R}^2/\mathbb{Z}^2}`, options: { color: RED } },
      ],
    },
    {
      label: '割る前の平面で類を見る — 斜めの格子で移り合う点が全部 1 つの類（a を ▶。どの平行四辺形にも 1 つずつ入る）',
      flat: true,
      play: 'a',
      view: { dims: 3, half: 4, xy: [-4, 4, -3, 3] },
      items: [
        { latex: 'a=0.2', param: 'a', options: slider(-2, 2) },
        { latex: String.raw`\mathbb{R}^2/\left\langle\left(2,0\right),\left(\frac12,\frac32\right)\right\rangle`, options: { color: BLUE, view: { view: 'cover' } } },
        { latex: String.raw`\left[\left(a,\frac{a}{2}\right)\right]_{\mathbb{R}^2/\left\langle\left(2,0\right),\left(\frac12,\frac32\right)\right\rangle}`, options: { color: RED } },
      ],
    },
    {
      label: '1 方向だけで割ると円柱 — 帯の左右の辺だけが貼り合わさる（▶。上と下は、表示範囲で切れているだけ）',
      view: { dims: 3, half: 3 },
      items: [
        { latex: 'c=1', param: 'c', options: slider(-3, 3, 0.1) },
        { latex: String.raw`\mathbb{R}^2/\left(6\mathbb{Z}\times\left\{0\right\}\right)`, options: { color: GREEN } },
        { latex: String.raw`\left[\left(0,c\right)\right]_{\mathbb{R}^2/\left(6\mathbb{Z}\times\left\{0\right\}\right)}`, options: { color: RED } },
      ],
    },
    {
      label: '帯の両端の貼り方を比べる — k = 1 なら円柱で縁は 2 本、k = −1 なら半回転ねじれたメビウスの帯で縁は 1 本（▶ で貼る。赤は (0, b) とその相手）',
      view: { dims: 3, half: 3.4 },
      items: [
        { latex: 'k=-1', param: 'k', options: slider(-1, 1, 2) },
        { latex: 'b=0.6', param: 'b', options: slider(-1, 1) },
        { latex: String.raw`M=\left[0,1\right]\times\left[-1,1\right]/\left(\left(0,t\right)\sim\left(1,kt\right)\right)`, options: { color: GREEN } },
        { latex: String.raw`\left[\left(0,b\right)\right]_{M}`, options: { color: RED } },
      ],
    },
    {
      label: 'クラインの壺 — 下の辺の点 (c, 0) を、左右が逆の (1 − c, 1) と貼る（▶。赤い 2 点が 1 点になる。壺が自分を通り抜けて見えるのは 3D に入れたから）',
      view: { dims: 3, half: 3.4 },
      items: [
        { latex: 'c=0.2', param: 'c', options: slider(0, 1) },
        { latex: String.raw`K=\left[0,1\right]^2/\left(\left(0,v\right)\sim\left(1,v\right),\left(u,0\right)\sim\left(1-u,1\right)\right)`, options: { color: PURPLE } },
        { latex: String.raw`\left[\left(c,0\right)\right]_{K}`, options: { color: RED } },
      ],
    },
    {
      label: '球面の向かい合う点を同じ点にすると射影平面 — 上の半球だけ残し、赤道の向かい合う点を貼る（▶。c = 0 で赤い 2 点が赤道に乗る）',
      view: { dims: 3, half: 2.6 },
      items: [
        { latex: 'c=0', param: 'c', options: slider(0, 1.5) },
        { latex: String.raw`P=S^2/\left(p\sim-p\right)`, options: { color: BLUE } },
        { latex: String.raw`\left[\left(0,\cos c,\sin c\right)\right]_{P}`, options: { color: RED } },
      ],
    },
    {
      label: '円板の縁を 1 点にすると球面 — 巾着のように縁をしぼる（▶。d = 1 では、縁の全部が赤い 1 つの類）',
      view: { dims: 3, half: 2.6 },
      items: [
        { latex: 'd=1', param: 'd', options: slider(0, 1) },
        { latex: String.raw`D^2/\partial D^2`, options: { color: GREEN } },
        { latex: String.raw`\left[\left(d,0\right)\right]_{D^2/\partial D^2}`, options: { color: RED } },
      ],
    },
    {
      label: '数直線を 0 で折ると半直線 — x と −x が同じ点。0 だけは相手がいない（a を ▶。弧で結んだ 2 点が 1 つの類）',
      flat: true,
      play: 'a',
      view: { dims: 3, half: 4, xy: [-4, 4, -1.6, 3.4] },
      items: [
        { latex: 'a=2', param: 'a', options: slider(-3.5, 3.5) },
        { latex: String.raw`\mathbb{R}/\left(x\sim-x\right)`, options: { color: BLUE, lineWidth: 4, view: { view: 'cover' } } },
        { latex: String.raw`\left[a\right]_{\mathbb{R}/\left(x\sim-x\right)}`, options: { color: RED } },
      ],
    },
    {
      label: '円周の向かい合う点を同じ点にしても円 — 2 回巻いた円に重なり、周の長さが半分になる（▶。赤は向かい合う 2 点）',
      flat: true,
      view: { dims: 3, half: 1.5, xy: [-1.6, 1.6, -1.25, 1.25] },
      items: [
        { latex: 'b=0.7', param: 'b', options: slider(0, 3.14) },
        { latex: String.raw`S^1/\left(p\sim-p\right)`, options: { color: PURPLE, lineWidth: 4 } },
        { latex: String.raw`\left[\left(\cos b,\sin b\right)\right]_{S^1/\left(p\sim-p\right)}`, options: { color: RED } },
      ],
    },
    {
      label: '円の点をつまんで回すと、数直線の点も動く — 円を 1 周するごとに a が 6 増える（赤い点はどれもつまめる。数直線の点は 6 ずつ離れた同じ類）',
      flat: true,
      view: { dims: 3, half: 5, xy: [-5, 5, -3.6, 3.6] },
      items: [
        { latex: 'a=1.2', param: 'a', options: slider(-12, 12, 0.1) },
        { latex: String.raw`\mathbb{R}/6\mathbb{Z}`, options: { color: BLUE, lineWidth: 4 } },
        { latex: String.raw`\frac{\mathbb{R}}{6\mathbb{Z}}`, options: { color: GREEN, view: { view: 'cover' } } },
        { latex: String.raw`\left[a\right]_{\mathbb{R}/6\mathbb{Z}}`, options: { color: RED } },
      ],
    },
    {
      label: '円の上の 2 点の近さ — 短いほうの弧の長さ。点が真向かいに来ると、最短の道が 2 本になって左右が入れ替わる（点をつまんで動かす）',
      flat: true,
      view: { dims: 3, half: 1.6, xy: [-1.7, 1.7, -1.25, 1.25] },
      items: [
        { latex: 'a=0.5', param: 'a', options: slider(-6, 6, 0.1) },
        { latex: 'b=2.7', param: 'b', options: slider(-6, 6, 0.1) },
        { latex: String.raw`\mathbb{R}/6\mathbb{Z}`, options: { color: BLUE, lineWidth: 3 } },
        { latex: String.raw`d\left(\left[a\right]_{\mathbb{R}/6\mathbb{Z}},\left[b\right]_{\mathbb{R}/6\mathbb{Z}}\right)`, options: { color: RED } },
      ],
    },
    {
      label: '正方形のトーラスでいちばん遠い点 — 真ん中では角への最短の道が 4 本。点を右へ引くと 2 本、上にも引くと 1 本（辺を越えると反対側から入る）',
      flat: true,
      view: { dims: 3, half: 1, xy: [-0.35, 1.35, -0.15, 1.15] },
      items: [
        { latex: 'a=0.5', param: 'a', options: slider(-1, 2, 0.05) },
        { latex: 'b=0.5', param: 'b', options: slider(-1, 2, 0.05) },
        { latex: String.raw`\mathbb{R}^2/\mathbb{Z}^2`, options: { color: BLUE, view: { view: 'domain' } } },
        { latex: String.raw`d\left(\left[\left(a,b\right)\right]_{\mathbb{R}^2/\mathbb{Z}^2},\left[\left(0,0\right)\right]_{\mathbb{R}^2/\mathbb{Z}^2}\right)`, options: { color: RED } },
      ],
    },
    {
      label: 'トーラスに巻く直線 — 傾き k が分数なら必ず閉じて、分母と分子が 2 つの向きの周の数になる（▶ で t が進む。k を替えて巻き数を見る）',
      view: { dims: 3, half: 3.2 },
      items: [
        { latex: 'k=1.5', param: 'k', options: slider(-3, 3, 0.25) },
        { latex: String.raw`\mathbb{R}^2/\mathbb{Z}^2`, options: { color: PURPLE } },
        { latex: String.raw`\left[\left(t,kt\right)\right]_{\mathbb{R}^2/\mathbb{Z}^2}`, options: { color: RED, lineWidth: 4 } },
      ],
    },
    {
      label: '閉じない直線 — 傾き √2 では、正方形の辺を越えるたびに違う高さから入り、同じ点に戻らない（▶。緑は √2 に近い 7/5 で、5 周と 7 周で閉じる）',
      flat: true,
      view: { dims: 3, half: 1, xy: [-0.35, 1.35, -0.15, 1.15] },
      items: [
        { latex: String.raw`\mathbb{R}^2/\mathbb{Z}^2`, options: { color: BLUE, view: { view: 'domain' } } },
        { latex: String.raw`\left[\left(t,\sqrt2t\right)\right]_{\mathbb{R}^2/\mathbb{Z}^2}`, options: { color: RED } },
        { latex: String.raw`\left[\left(t,\frac75t\right)\right]_{\mathbb{R}^2/\mathbb{Z}^2}`, options: { color: GREEN } },
      ],
    },
    {
      label: '同じ正方形の 4 通りの貼り方 — j は左右、k は上下の辺の向き（1 で同じ、−1 で逆）。どちらも 1 ならトーラス、片方だけ −1 ならクラインの壺、どちらも −1 なら射影平面（▶ で貼る。名前は行の説明に出る）',
      view: { dims: 3, half: 3 },
      items: [
        { latex: 'j=-1', param: 'j', options: slider(-1, 1, 2) },
        { latex: 'k=-1', param: 'k', options: slider(-1, 1, 2) },
        {
          latex: String.raw`\left[0,1\right]^2/\left(\left(0,v\right)\sim\left(1,\frac12+j\left(v-\frac12\right)\right),\left(u,0\right)\sim\left(\frac12+k\left(u-\frac12\right),1\right)\right)`,
          options: { color: ORANGE },
        },
      ],
    },
    {
      label: '格子の基底を取り替えても、同じトーラス — n を動かすと平行四辺形は傾くのに、格子の点も赤い類の点も動かない。面積もずっと 1',
      flat: true,
      play: 'n',
      view: { dims: 3, half: 3, xy: [-3.2, 3.2, -2.3, 2.3] },
      items: [
        { latex: 'n=1', param: 'n', options: slider(-3, 3, 1) },
        { latex: 'a=0.3', param: 'a', options: slider(-1, 1) },
        { latex: 'b=0.4', param: 'b', options: slider(-1, 1) },
        { latex: String.raw`\mathbb{R}^2/\left\langle\left(1,0\right),\left(n,1\right)\right\rangle`, options: { color: BLUE, view: { view: 'cover' } } },
        { latex: String.raw`\left[\left(a,b\right)\right]_{\mathbb{R}^2/\left\langle\left(1,0\right),\left(n,1\right)\right\rangle}`, options: { color: RED } },
      ],
    },
    {
      label: 'トーラスの上では、2 本の「直線」が何度も交わる — 傾き n の赤と傾き −1 の緑は、n + 1 か所で出会う（n を動かして数える。辺の上の点は、向かいの辺と合わせて 1 か所）',
      flat: true,
      view: { dims: 3, half: 1, xy: [-0.35, 1.35, -0.15, 1.15] },
      items: [
        { latex: 'n=2', param: 'n', options: slider(0, 6, 1) },
        { latex: String.raw`\mathbb{R}^2/\mathbb{Z}^2`, options: { color: BLUE, view: { view: 'domain' } } },
        { latex: String.raw`\left[\left(t,nt\right)\right]_{\mathbb{R}^2/\mathbb{Z}^2}`, options: { color: RED } },
        { latex: String.raw`\left[\left(t,-t\right)\right]_{\mathbb{R}^2/\mathbb{Z}^2}`, options: { color: GREEN } },
      ],
    },
    {
      label: '円柱に巻いたらせんは、広げるとまっすぐ — 1 周ごとに 6k だけ上がる（▶ で帯が丸まり、線が延びる。k = 0 のときだけ、1 周で元に戻る）',
      view: { dims: 3, half: 3 },
      items: [
        { latex: 'k=0.2', param: 'k', options: slider(-1, 1, 0.05) },
        { latex: String.raw`\mathbb{R}^2/\left(6\mathbb{Z}\times\left\{0\right\}\right)`, options: { color: BLUE } },
        { latex: String.raw`\left[\left(t,kt\right)\right]_{\mathbb{R}^2/\left(6\mathbb{Z}\times\left\{0\right\}\right)}`, options: { color: RED, lineWidth: 4 } },
      ],
    },
    {
      label: '割る側が詰まっている商 ℝ/ℚ — 青 [0] と橙 [√2] は同じ点を 1 つも持たないのに、どちらもどんな短い区間にも入る（▶ で分母を増やす）。だから円や区間の形にはならない。√2 と 1/2 + √2 は同じ類',
      flat: true,
      view: { dims: 3, half: 1, xy: [-1.1, 1.1, -0.8, 0.8] },
      items: [
        { latex: String.raw`\mathbb{R}/\mathbb{Q}`, options: { color: BLUE } },
        { latex: String.raw`\left[\sqrt2\right]_{\mathbb{R}/\mathbb{Q}}=\left[\frac12+\sqrt2\right]_{\mathbb{R}/\mathbb{Q}}`, options: { color: ORANGE } },
      ],
    },
  ],
  '点集合位相': [
    {
      label: '整数と √2 の整数倍を足すと、数直線が埋まっていく — 係数を ±1, ±2, … と増やすと、すき間がどこでも縮む（▶）。1/2 と 1/3 なら、1/6 おきで止まる（2 行目）',
      flat: true,
      view: { dims: 3, half: 2, xy: [-2.1, 2.1, -1.4, 1.4] },
      items: [
        { latex: String.raw`\mathbb{Z}+\sqrt2\mathbb{Z}`, options: { color: PURPLE } },
        { latex: String.raw`\frac12\mathbb{Z}+\frac13\mathbb{Z}`, options: { color: RED } },
      ],
    },
  ],
  '数論と保型形式': [
    {
      label: '4 を足し続けると、いくつの輪に分かれるか — n で割った余りの円に +4 の矢印。輪の数は n と 4 の最大公約数（n を ▶）',
      flat: true,
      play: 'n',
      view: { dims: 3, half: 3, xy: [-3.4, 3.4, -3, 3] },
      items: [
        { latex: 'n=12', param: 'n', options: slider(6, 16, 1) },
        { latex: String.raw`\mathbb{Z}/n\mathbb{Z}`, options: { color: BLUE, view: { step: '4' } } },
      ],
    },
    {
      label: '時計の針と余りの足し算 — h 時の k 時間後は、12 で割った余り（緑が h、赤が h + k。0 は右端で、左回りに進む。k を 12 増やすと同じ点）',
      flat: true,
      play: 'k',
      view: { dims: 3, half: 2.6, xy: [-3.2, 3.2, -2.4, 2.4] },
      items: [
        { latex: 'h=10', param: 'h', options: slider(0, 11, 1) },
        { latex: 'k=5', param: 'k', options: slider(0, 24, 1) },
        { latex: String.raw`\mathbb{R}/12\mathbb{Z}`, options: { color: '#aaaaaa' } },
        { latex: String.raw`\mathbb{Z}/12\mathbb{Z}`, options: { color: BLUE } },
        { latex: String.raw`\left[h\right]_{\mathbb{Z}/12\mathbb{Z}}`, options: { color: GREEN } },
        { latex: String.raw`\left[h+k\right]_{\mathbb{Z}/12\mathbb{Z}}`, options: { color: RED } },
      ],
    },
    {
      label: 'n で割った余りの中で、どの数も割り切れる数（内側に赤い点） — n と 1 のほかに共通の約数が無い数は、何かを掛けると 1 に戻る。n が素数なら 0 のほかは全部（n を ▶）',
      flat: true,
      play: 'n',
      view: { dims: 3, half: 3, xy: [-3.6, 3.6, -2.8, 2.8] },
      items: [
        { latex: 'n=12', param: 'n', options: slider(6, 16, 1) },
        {
          latex: String.raw`\left\{\frac{0.85n}{2\pi}\left(\cos\frac{2\pi j}{n},\sin\frac{2\pi j}{n}\right)\mid j\in\mathbb{Z},1\le j\le n,\gcd\left(j,n\right)=1\right\}`,
          options: { color: RED },
        },
        { latex: String.raw`\mathbb{Z}/n\mathbb{Z}`, options: { color: BLUE } },
      ],
    },
    {
      label: '1 で割った余りで見た分数 — 青は分母が 12 までの分数。赤い p/q は、約分した分母の回数だけ足すと 0 に戻る（p と q を動かす）',
      flat: true,
      view: { dims: 3, half: 0.22, xy: [-0.28, 0.28, -0.21, 0.21] },
      items: [
        { latex: 'p=1', param: 'p', options: slider(-12, 12, 1) },
        { latex: 'q=6', param: 'q', options: slider(1, 12, 1) },
        { latex: String.raw`\mathbb{Q}/\mathbb{Z}`, options: { color: BLUE, view: { q: 12 } } },
        { latex: String.raw`\left[\frac{p}{q}\right]_{\mathbb{Q}/\mathbb{Z}}`, options: { color: RED } },
      ],
    },
    {
      label: '整数の点を格子で割ると、類の数は平行四辺形の面積 — (m, 1) と (0, 3) なら 3m 個（m を動かす。辺の上の点は、向かいの辺の点と同じ類）',
      flat: true,
      view: { dims: 3, half: 5, xy: [-2.5, 6.5, -1, 5.5] },
      items: [
        { latex: 'm=3', param: 'm', options: slider(1, 5, 1) },
        { latex: String.raw`\mathbb{Z}^2/\left\langle\left(m,1\right),\left(0,3\right)\right\rangle`, options: { color: PURPLE, view: { view: 'domain' } } },
      ],
    },
    {
      label: '見た目が同じでも違う類 — 0 と 10⁻²⁰ は画面では重なるが、差が整数でないので別の類。0.1 + 0.2 と 1.3 は同じ類',
      flat: true,
      view: { dims: 3, half: 1, xy: [-0.3, 0.3, -0.24, 0.24] },
      items: [
        { latex: String.raw`\mathbb{R}/\mathbb{Z}`, options: { color: BLUE } },
        { latex: String.raw`\left[0\right]_{\mathbb{R}/\mathbb{Z}}=\left[10^{-20}\right]_{\mathbb{R}/\mathbb{Z}}`, options: { color: RED } },
        { latex: String.raw`\left[0.1+0.2\right]_{\mathbb{R}/\mathbb{Z}}=\left[1.3\right]_{\mathbb{R}/\mathbb{Z}}`, options: { color: GREEN } },
      ],
    },
    {
      label: '格子の点を格子で割った有限の群 — ℤ/4ℤ × ℤ/5ℤ はトーラスの上の 20 点。どの点も隣は 4 つ（▶ で長方形から貼る）',
      view: { dims: 3, half: 3.2 },
      items: [{ latex: String.raw`\mathbb{Z}/4\mathbb{Z}\times\mathbb{Z}/5\mathbb{Z}`, options: { color: PURPLE } }],
    },
    {
      label: '等間隔の点が重なる所 — a おきの点（青）と 4 おきの点（緑）の両方に入る赤い点は、a と 4 の最小公倍数おき（a を ▶）',
      flat: true,
      play: 'a',
      view: { dims: 3, half: 26, xy: [-26, 26, -17, 17] },
      items: [
        { latex: 'a=6', param: 'a', options: slider(1, 12, 1) },
        // 重なった点は、上の行が手前に出る
        { latex: String.raw`a\mathbb{Z}\cap4\mathbb{Z}`, options: { color: RED, view: { line: true } } },
        { latex: String.raw`a\mathbb{Z}`, options: { color: BLUE } },
        { latex: String.raw`4\mathbb{Z}`, options: { color: GREEN } },
      ],
    },
    {
      label: '1 と複素数 p + qi で張る格子 — p を 1 増やすと、同じ格子に戻る（p を ▶。q を小さくすると、横の列が近づく）',
      flat: true,
      play: 'p',
      view: { dims: 3, half: 3, xy: [-3.4, 3.4, -2.4, 2.4] },
      items: [
        { latex: 'p=0.5', param: 'p', options: slider(0, 1) },
        { latex: 'q=0.87', param: 'q', options: slider(0.2, 2) },
        { latex: String.raw`\mathbb{Z}+\left(p+qi\right)\mathbb{Z}`, options: { color: BLUE } },
      ],
    },
    {
      label: '円周の上の有理数の点 — t = p/q を分母の小さい順に入れる（▶）。t = 1/2 の (3/5, 4/5) は 3 : 4 : 5 の直角三角形。点は円のどこにも詰まっていく',
      flat: true,
      view: { dims: 3, half: 1.3, xy: [-1.8, 1.8, -1.25, 1.25] },
      items: [
        { latex: String.raw`\left\{\left(\frac{1-t^2}{1+t^2},\frac{2t}{1+t^2}\right)\mid t\in\mathbb{Q}\right\}`, options: { color: RED } },
      ],
    },
  ],
}
