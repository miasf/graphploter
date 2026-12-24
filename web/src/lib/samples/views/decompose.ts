// 内積・直交化・分解と誤差のサンプル（文書 37 の LN6。計算エンジンは core/src/views/decompose.rs）
import type { ViewSamples } from './index.ts'

const slider = (min: number, max: number, step?: number) => ({ slider: { min, max, complex: false, stack: false, ...(step ? { step } : {}) } })
const R = String.raw

export const SAMPLES: ViewSamples = {
  'ベクトル・行列': [
    {
      label: 'どんな行列も「回す・伸ばす・回す」だけでできている — ▶ を押すと、単位円がまず回り、横と縦に伸び縮みし、もう 1 度回って A の行き先に着く。a を動かして行列を変えても、いつもこの 3 つの動きに分けられる。色の矢印は、最後まで直角のまま運ばれる 2 つの向き',
      flat: true,
      view: { dims: 3, half: 3.6 },
      items: [
        { latex: 'a=1.5', param: 'a', options: slider(-2, 2) },
        { latex: R`A=\begin{pmatrix}1&a\\0.5&2\end{pmatrix}`, options: { visible: false } },
        { latex: R`\left(U,\Sigma,V\right)=\operatorname{svd}\left(A\right)`, options: { color: '#2d70b3', lineWidth: 4 } },
        { latex: R`U\Sigma V^{\mathsf T}=A` },
      ],
    },
    {
      label: '直角は、長さの測り方で変わる — だ円は「長さ 1」の点を集めた線。矢印 2 本は、この測り方で長さ 1、しかも直角。s が 0 なら見慣れた円と直角で、s を動かすと円がつぶれ、直角も斜めに見えてくる。1 本目の先はいつもだ円の上で横を向く',
      flat: true,
      view: { dims: 3, half: 2.2 },
      play: 's',
      items: [
        { latex: 's=0.6', param: 's', options: slider(-0.9, 0.9) },
        { latex: R`G=\begin{pmatrix}1&s\\s&1\end{pmatrix}`, options: { visible: false } },
        { latex: R`\lVert\left(x,y\right)\rVert_G=1`, options: { color: '#999999', lineWidth: 3 } },
        { latex: R`P=\operatorname{gramschmidt}_{G}\left(\left(1,0\right),\left(0,1\right)\right)`, options: { color: '#c74440', lineWidth: 5 } },
        { latex: R`P^{\mathsf T}GP=I` },
        { latex: R`P^{\mathsf T}P=I` },
      ],
    },
  ],
  フーリエ: [
    {
      label: '1, x, x², x³ を直角にそろえると、名前のある曲線になる — 2 つの関数の内積を「掛けて −1 から 1 まで足したもの」と決め、順に直角にしていく。重みの強さ a が 0 ならルジャンドル多項式の形。a を大きくすると、端を軽く見る別の多項式の族に変わる',
      flat: true,
      view: { dims: 3, half: 1.6 },
      items: [
        { latex: 'a=0', param: 'a', options: slider(0, 4, 1) },
        { latex: R`H\left(f,g\right)=\int_{-1}^{1}f\left(t\right)g\left(t\right)\left(1-t^2\right)^{a}dt` },
        { latex: R`y=\operatorname{gramschmidt}_{H}\left(1,x,x^2,x^3\right)`, options: { color: '#2d70b3', lineWidth: 4 } },
      ],
    },
  ],
  '確率・統計・情報': [
    {
      label: '1 つの点だけを重く見る直線 — 4 つの点に直線を当てはめる。m は、右から 2 つ目の飛び出した点を何倍だいじに見るか。0 なら無視し、1 ならどれも同じ、大きくするほど直線がその点に引き寄せられる',
      flat: true,
      view: { dims: 3, half: 4, xy: [-1, 5, -1, 5] },
      play: 'm',
      items: [
        { latex: 'm=1', param: 'm', options: slider(0, 20) },
        { latex: R`A=\begin{pmatrix}1&0\\1&1\\1&2\\1&3\end{pmatrix}`, options: { visible: false } },
        { latex: R`b=\begin{pmatrix}0.5\\1\\4\\2\end{pmatrix}`, options: { visible: false } },
        { latex: R`W=\begin{pmatrix}1&0&0&0\\0&1&0&0\\0&0&m&0\\0&0&0&1\end{pmatrix}`, options: { visible: false } },
        { latex: R`c=\operatorname{lstsq}\left(A,b,W\right)`, options: { visible: false } },
        { latex: R`y=c_1+c_2x`, options: { color: '#2d70b3', lineWidth: 4 } },
        { latex: R`\left[\left(0,0.5\right),\left(1,1\right),\left(2,4\right),\left(3,2\right)\right]`, options: { color: '#c74440', lineWidth: 5 } },
      ],
    },
  ],
  数値計算と信号: [
    {
      label: '絵を、ほんの少しの数で書き直す — 24 × 32 マスの絵を「縦の並び × 横の並び」を大きい順に k 個だけ足して作る。k が 1 では縞、2、3 と増やすたびに模様が戻る。式の下のグラフは 1 つずつの大きさで、急に小さくなった先は、足しても絵がほとんど変わらない',
      flat: true,
      view: { dims: 3, half: 18, xy: [-2, 35, -26, 2] },
      items: [
        { latex: 'k=2', param: 'k', options: slider(0, 8, 1) },
        { latex: R`c\left(i,j\right)=e^{-\frac{\left(i-9\right)^2+\left(j-12\right)^2}{40}}+e^{-\frac{\left(i-16+0.3j\right)^2}{12}}`, options: { visible: false } },
        { latex: R`\operatorname{lowrank}\left(c,k,24,32\right)` },
      ],
    },
    {
      label: '小さな数で割ると、答えが飛んでいく — 2 本の直線の交点を、1 回計算するたびに d 桁に丸めながら求める。赤は 1 つ目の式の小さな係数 0.007 でそのまま割った答え、緑は 2 つの式を入れ替えて、大きな係数 0.9 で割った答え。d を 1 つずつ上げると、赤は左右に飛びながら交点に近づき、緑は初めから交点のそばにいる',
      flat: true,
      view: { dims: 3, half: 3, xy: [-3.4, 3, -1.4, 3] },
      items: [
        { latex: 'd=2', param: 'd', options: slider(1, 6, 1) },
        { latex: R`A=\begin{pmatrix}0.007&1.3\\0.9&0.6\end{pmatrix}`, options: { visible: false } },
        { latex: R`0.007x+1.3y=0.9`, options: { color: '#999999', lineWidth: 2 } },
        { latex: R`0.9x+0.6y=1.7`, options: { color: '#999999', lineWidth: 2 } },
        { latex: R`\operatorname{roundsolve}\left(A,\left(0.9,1.7\right),d\right)`, options: { color: '#c74440', lineWidth: 6 } },
        { latex: R`\operatorname{pivotsolve}\left(A,\left(0.9,1.7\right),d\right)`, options: { color: '#388c46', lineWidth: 6 } },
      ],
    },
  ],
}
