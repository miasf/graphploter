// 欄「有限個の点と離散の量」「1 つ動かして量を読む」: 番号 n・段 k・向きなどを 1 つ動かすと、答えが手で計算できる例。
// 前半は番号つきの点・数の並び、後半は曲線・ベクトル・集合。項目の前の注は、画面で確かめた正しい答え
// 大きい n での速さは、サンプルではなく試験で見る（core/tests/）
import type { Sample, SampleGroup } from '../samples.ts'
import { BLACK, BLUE, GRAY, GREEN, hidden, knob, ORANGE, PURPLE, RED } from './live.ts'

const F = String.raw
/** 値だけを式の横に出し、値の高さの線・面は見せない行 */
const quiet = { opacity: 0, grid: { enabled: false, x: 1, y: 1, z: 0, u: 1, v: 1, w: 1, width: 1 } }
const dot = (color: string, lineWidth = 8) => ({ color, lineWidth })

const numbered: Sample[] = [
  {
    // 8n 個。(i, i²) の上に k = 0, …, 7 の 8 個ずつ
    label: '射影で重なる格子点（放物線上の n 点と番号 k）',
    openFolder: true, play: 'n',
    view: { dims: 3, half: 6, xy: [-1, 7, -1, 27] },
    items: [
      knob('n', 5, 1, 6, 1),
      { latex: F`P=\{(i,i^2,k)\mid i,k\in\mathbb Z,\ 0\le i<n,\ 0\le k<8\}`, options: dot(BLUE, 5) },
      { latex: F`\{(i,i^2,-1)\mid i\in\mathbb Z,\ 0\le i<n\}`, options: dot(RED) },
      { latex: F`\#P`, options: { color: BLUE, ...quiet } },
    ],
  },
  {
    // どちらも a² 個、上下の和は 0
    label: '原点の上下に対称な点集合（高さ ij/4 と −ij/4）',
    openFolder: true, play: 'a',
    view: { dims: 3, half: 7, xy: [0, 7, 0, 7] },
    items: [
      knob('a', 4, 1, 6, 1),
      { latex: F`P=\{(i,j,\frac{ij}4)\mid i,j\in\{1,\ldots,a\}\}`, options: dot(BLUE, 6) },
      { latex: F`M=\{(i,j,-\frac{ij}4)\mid i,j\in\{1,\ldots,a\}\}`, options: dot(RED, 6) },
      { latex: F`\#P-\#M`, options: { color: BLACK, ...quiet } },
    ],
  },
  {
    // M_ij(a) は i = j ≤ a だけ 1
    // 隠した T の表の場所を空けるので、M の表は x = 9 から右に出る
    label: '3 つの添字をもつ配列の部分和（単位行列になる和）',
    openFolder: true, play: 'a', flat: true,
    view: { dims: 3, half: 5, xy: [7.5, 17, -8, 1.5] },
    items: [
      knob('a', 2, 1, 7, 1),
      { latex: F`T_{ijk}=\mathbf{1}_{i=j=k},\quad 1\le i,j,k\le7`, options: { ...hidden } },
      { latex: F`M_{ij}=\sum_{k=1}^aT_{ijk},\quad 1\le i,j\le7`, options: { color: BLUE } },
    ],
  },
  {
    // どの k の面も階数 1、k 枚目は 1 枚目の 1/k
    label: '配列の定数倍（成分 i(−1)ʲ/k の表）',
    openFolder: true, play: 'k', flat: true,
    view: { dims: 3, half: 5, xy: [-1.5, 8, -8, 1.5] },
    items: [
      knob('k', 1, 1, 6, 1),
      { latex: F`T_{ij}=\frac{i(-1)^j}{k},\quad 1\le i,j\le7`, options: { color: BLUE } },
      { latex: F`k\,T_{32}`, options: { color: BLACK, ...quiet } },
    ],
  },
  {
    // 4 個: (0,0,0), (0,1,1), (1,0,1), (1,1,0)
    label: '立方体の頂点と正四面体（座標の和の偶奇）',
    openFolder: true,
    view: { dims: 3, half: 1.2, xy: [-0.3, 1.3, -0.3, 1.3] },
    items: [
      { latex: F`E=\{x\in\{0,1\}^3\mid\sum_{i=1}^3x_i\equiv0\pmod2\}`, options: dot(RED, 9) },
      { latex: F`\{x\in\{0,1\}^3\mid\sum_{i=1}^3x_i\equiv1\pmod2\}`, options: dot(BLUE, 6) },
      { latex: F`\#E`, options: { color: RED, ...quiet } },
    ],
  },
  {
    // 3 票なら真の角は 4 個。和が 2 以上
    label: '多数決関数としきい値（立方体の 8 頂点）',
    openFolder: true, play: 'm',
    view: { dims: 3, half: 1.2, xy: [-0.3, 1.3, -0.3, 1.3] },
    items: [
      knob('m', 1, 0, 3, 1),
      { latex: F`A=\{x\in\{0,1\}^3\mid2\sum_{i=1}^3x_i>3\}`, options: dot(RED, 10) },
      { latex: F`\{x\in\{0,1\}^3\mid2\sum_{i=1}^3x_i<3\}`, options: dot(GRAY, 6) },
      { latex: 'x+y+z=m', options: { color: PURPLE, opacity: 0.35 } },
      { latex: F`\#A`, options: { color: RED, ...quiet } },
    ],
  },
  {
    // 階数はいつも 2。左上の 2 次の小行列式は 2·13 − 5² = 1
    label: 'ハンケル行列の階数（数列 2ʲ + 3ʲ）',
    openFolder: true, play: 'n', flat: true,
    view: { dims: 3, half: 5, xy: [-1.5, 9, -9, 1.5] },
    items: [
      knob('n', 7, 2, 8, 1),
      { latex: 's_j=2^j+3^j', options: { ...hidden } },
      { latex: F`H=(s_{i+j})_{0\le i,j<n}`, options: { ...hidden } },
      { latex: F`K_{ij}=2^{i+j}+3^{i+j},\quad 0\le i,j<n`, options: { color: BLUE } },
      { latex: F`\operatorname{rank}H`, options: { color: BLACK, ...quiet } },
      { latex: F`\det H`, options: { color: RED, ...quiet } },
    ],
  },
  {
    // 先頭は 0、平均は 1/8、最大は 1
    label: 'ダウンサンプリングの比較（先頭・平均・最大値）',
    flat: true, openFolder: true,
    view: { dims: 3, half: 5, xy: [-2, 34, -0.15, 1.2] },
    aspect: 20,
    items: [
      { latex: F`s(j)=\mathbf{1}_{j\bmod8=1}`, options: { ...hidden } },
      { latex: F`\{(j,s(j))\mid j\in\{0,\ldots,31\}\}`, options: dot(BLUE, 5) },
      { latex: F`\{(8k+3.5,s(8k))\mid k\in\{0,\ldots,3\}\}`, options: dot(ORANGE, 9) },
      { latex: F`\{(8k+3.5,\frac18\sum_{j=8k}^{8k+7}s(j))\mid k\in\{0,\ldots,3\}\}`, options: dot(GREEN, 9) },
      { latex: F`\{(8k+3.5,\max_{8k\le j\le8k+7}s(j))\mid k\in\{0,\ldots,3\}\}`, options: dot(RED, 9) },
    ],
  },
  {
    // 1 段後は 1/2 と両隣 1/4、和はいつも 1。k 段後の値は二項係数 C(2k, k+j)/4^k を輪に巻いたもの
    label: '円環上の拡散（隣り合う 3 点の重み 1 : 2 : 1 の平均）',
    openFolder: true, play: 'k',
    view: { dims: 3, half: 1.6 },
    items: [
      knob('k', 1, 0, 12, 1),
      { latex: F`u(j)=4^{-k}\sum_{m=-2}^{2}\binom{2k}{k+j+12m}`, options: { ...hidden } },
      { latex: F`\{(\cos\frac{\pi j}6,\sin\frac{\pi j}6,u(j))\mid j\in\{0,\ldots,11\}\}`, options: dot(RED, 9) },
      { latex: F`(\cos t,\sin t,0)`, options: { color: GRAY, ranges: { t: ['0', '2\\pi'] } } },
      { latex: F`\sum_{j=0}^{11}u(j)`, options: { color: BLACK, ...quiet } },
    ],
  },
  {
    // n = 8 段で元に戻る
    label: '巡回シフト（8 個の値の移動）',
    flat: true, openFolder: true, play: 'k',
    view: { dims: 3, half: 5, xy: [-1, 8, -1, 8] },
    items: [
      knob('k', 2, 0, 8, 1),
      { latex: F`\{(i,i)\mid i\in\{0,\ldots,7\}\}`, options: { ...dot(GRAY, 5), opacity: 0.5 } },
      { latex: F`\{(i,(i-k)\bmod8)\mid i\in\{0,\ldots,7\}\}`, options: dot(BLUE, 9) },
    ],
  },
  {
    // t についての平均は 0、2 乗の平均の平方根は 1
    label: '単純平均と二乗平均平方根（符号が反転する市松模様）',
    flat: true, openFolder: true, play: 't_0',
    view: { dims: 3, half: 5, xy: [-1.5, 7, -7, 1.5] },
    items: [
      knob('t_0', 0, 0, 3, 1),
      { latex: F`V_{ij}=(-1)^{i+j+t_0},\quad 0\le i,j\le5`, options: { color: BLUE } },
      { latex: F`\frac14\sum_{t=0}^3(-1)^{1+2+t}`, options: { color: BLACK, ...quiet } },
      { latex: F`\sqrt{\frac14\sum_{t=0}^3\left((-1)^{1+2+t}\right)^2}`, options: { color: RED, ...quiet } },
    ],
  },
  {
    // 値は 1 か 3 だけ。3 のマスは i + j ≥ c
    label: '番号による領域の区分（ラベル 1 と 3）',
    flat: true, openFolder: true, play: 'c',
    view: { dims: 3, half: 5, xy: [-1.5, 7, -7, 1.5] },
    items: [
      knob('c', 5, 0, 11, 1),
      { latex: F`L_{ij}=1+2\cdot\mathbf{1}_{i+j\ge c},\quad 0\le i,j\le5`, options: { color: BLUE } },
    ],
  },
  {
    // 1 つの箱は 1 × 2 × 4、体積 8
    label: '直方体の格子分割と体積（1 : 2 : 4 の小直方体）',
    openFolder: true, play: 'n',
    view: { dims: 3, half: 6, xy: [-3, 9, -3, 9] },
    items: [
      knob('n', 2, 1, 2, 1),
      { latex: F`[0,n]\times[0,2n]\times[0,4n]`, options: { color: BLUE, opacity: 0.25 } },
      { latex: F`\{(i+\frac12,2j+1,4k+2)\mid i,j,k\in\{0,\ldots,n-1\}\}`, options: dot(RED, 8) },
      { latex: F`8n^3`, options: { color: BLUE, ...quiet } },
    ],
  },
  {
    // y = 0 で 2 個（(1,0), (0,1)）、y = 1 で 1 個（(0,0)）、間は 0 個
    label: '混合整数方程式の解（x₁ + x₂ + y = 1）',
    openFolder: true, play: 'h',
    view: { dims: 3, half: 1.2, xy: [-0.4, 1.4, -0.4, 1.4] },
    items: [
      knob('h', 0.5, 0, 1, 0.05),
      { latex: F`\{(1,0,0),(0,1,0),(0,0,1)\}`, options: dot(RED, 10) },
      { latex: 'z=h', options: { color: PURPLE, opacity: 0.3 } },
      { latex: F`\{(p,q,h)\mid p,q\in\{0,1\}\}`, options: dot(GRAY, 5) },
      { latex: F`\#\{(p,q)\in\{0,1\}^2\mid p+q+h=1\}`, options: { color: BLACK, ...quiet } },
    ],
  },
  {
    // n + 1 個の平均は v/(n + 1)
    label: '平均と外れ値（原点の n 個と点 (1, 2)）',
    openFolder: true, play: 'n', flat: true,
    view: { dims: 3, half: 2, xy: [-0.6, 2, -0.3, 2.3] },
    items: [
      knob('n', 1, 1, 20, 1),
      { latex: F`v=(1,2)`, options: { ...hidden } },
      { latex: F`p_i=\begin{cases}0\cdot v&1\le i\le n\\v&i=n+1\end{cases}`, options: { ...hidden } },
      { latex: F`\{p_i\mid i\in\{1,\ldots,n+1\}\}`, options: dot(BLUE) },
      { latex: F`\frac1{n+1}\sum_{i=1}^{n+1}p_i`, options: dot(RED) },
    ],
  },
  {
    // T(x) はいつも (1, 1)
    label: '差分の平行移動不変性（隣り合う数の差）',
    openFolder: true, play: 'a', flat: true,
    view: { dims: 3, half: 5, xy: [-1, 5, -2, 7] },
    items: [
      knob('a', 0, -3, 3, 0.05),
      { latex: F`x_i=i+a,\quad 1\le i\le3`, options: dot(BLUE) },
      { latex: F`T(x)=(x_{i+1}-x_i)_{i=1}^{2}`, options: { ...hidden } },
      { latex: F`T(x)`, options: dot(RED) },
    ],
  },
  {
    // t = 0 の 1 行目は 1111, 1112, …, 1117、t = 1 では 1111, 2111, …, 7111。t = 2 で t = 0 と同じ表
    // 隠した T の表の場所を空けるので、M の表は x = 9 から右に出る
    label: '配列の添字の入れ替え（1 番目と 4 番目）',
    openFolder: true, play: 't', flat: true,
    view: { dims: 3, half: 3, xy: [8, 17.2, -8.2, 0.8] },
    items: [
      knob('t', 0, 0, 2, 1),
      { latex: F`T_{ijkl}=1000i+100j+10k+l,\quad 1\le i,j,k,l\le7`, options: { ...hidden } },
      { latex: F`M_{il}=\begin{cases}T_{l11i}&t=1\\T_{i11l}&t\ne1\end{cases},\quad 1\le i,l\le7`, options: { color: BLUE } },
    ],
  },
  {
    // どの k でも c_j = 1/8
    label: '置換行列と列ごとの平均（1 の位置の移動）',
    openFolder: true, play: 'k', flat: true,
    view: { dims: 3, half: 5, xy: [-1.5, 10.5, -9.2, 2] },
    items: [
      knob('k', 0, 0, 16, 1),
      { latex: F`X_{ij}=[j=1+((k+i)\bmod8)],\quad 1\le i,j\le8`, options: { color: BLUE } },
      { latex: F`c_j=\frac18\sum_{i=1}^8X_{ij},\quad 1\le j\le8`, options: { ...hidden } },
      { latex: F`\{(j,1+c_j)\mid j\in\{1,\ldots,8\}\}`, options: dot(RED) },
    ],
  },
  {
    // 点は n の半分（奇数の番号だけ）
    label: '欠測値 NA のある数列（奇数番だけの観測）',
    openFolder: true, play: 'n', flat: true,
    view: { dims: 3, half: 5, xy: [-1, 31, -1.5, 8] },
    aspect: 2,
    items: [
      knob('n', 10, 1, 30, 1),
      { latex: F`a_i=\begin{cases}i\bmod7&i\text{ odd}\\\mathrm{NA}&i\text{ even}\end{cases},\quad 0\le i<n`, options: dot(BLUE) },
    ],
  },
  {
    // 辺は n 2ⁿ⁻¹ 本: 1, 4, 12, 32
    label: 'べき集合のハッセ図（元を 1 つ加える矢印）',
    openFolder: true, flat: true,
    view: { dims: 3, half: 5, xy: [-6, 6, -5, 5] },
    items: [
      knob('n', 3, 1, 4, 1),
      { latex: F`V=\mathcal P(\{1,\ldots,n\})`, options: { ...hidden } },
      { latex: F`E=\{(A,B)\in V^2\mid A\subsetneq B,\ \#B=\#A+1\}`, options: { color: BLUE } },
      { latex: F`\#E`, options: { color: BLACK, ...quiet } },
    ],
  },
  {
    // n = 4: 点 24・辺 36
    label: '対称群のケイリーグラフ（隣り合う 2 つの互換）',
    openFolder: true, flat: true,
    view: { dims: 3, half: 5, xy: [-6, 6, -5, 5] },
    items: [
      knob('n', 3, 2, 4, 1),
      { latex: F`E=\{\{\sigma,\sigma\circ(i\ i+1)\}\mid\sigma\in S_n,\ 1\le i<n\}`, options: { color: PURPLE } },
      { latex: F`\#E`, options: { color: BLACK, ...quiet } },
    ],
  },
  {
    // n = 4: 点 6・辺 12（正八面体のつながり方）
    label: 'ジョンソングラフ J(n, 2)（2 個の元の組）',
    openFolder: true, flat: true,
    view: { dims: 3, half: 5, xy: [-6, 6, -5, 5] },
    items: [
      knob('n', 4, 3, 5, 1),
      { latex: F`V=\{A\subseteq\{1,\ldots,n\}\mid\#A=2\}`, options: { ...hidden } },
      { latex: F`E=\{\{A,B\}\mid A,B\in V,\ \#(A\triangle B)=2\}`, options: { color: GREEN } },
      { latex: F`\#E`, options: { color: BLACK, ...quiet } },
    ],
  },
]

const measured: Sample[] = [
  {
    // H = I − 2uuᵀ、det H = −1、H² = I
    label: 'ハウスホルダー変換（鏡映の繰り返しと行列式）',
    openFolder: true, play: 'k',
    view: { dims: 3, half: 1.4 },
    items: [
      knob('k', 1, 0, 4, 1),
      { latex: F`u=\frac1{\sqrt3}(1,1,1)^\top`, options: { ...hidden } },
      { latex: F`H=I_3-2uu^\top`, options: { ...hidden } },
      { latex: 'x+y+z=0', options: { color: GRAY, opacity: 0.35 } },
      { latex: F`H^k(1,0,0)`, options: { color: RED, lineWidth: 6 } },
      { latex: F`\det(H^k)`, options: { color: BLACK, ...quiet } },
    ],
  },
  {
    // det(e₁, (s, 1 − s, 0), e₃) = 1 − s
    label: '行列式と平行六面体の符号付き体積',
    openFolder: true, play: 's',
    view: { dims: 3, half: 1.6, xy: [-0.6, 2.4, -1.5, 1.5] },
    items: [
      knob('s', 0.4, 0, 2, 0.05),
      { latex: F`a=(1,0,0)`, options: { color: BLUE, lineWidth: 6 } },
      { latex: F`b=(s,1-s,0)`, options: { color: RED, lineWidth: 6 } },
      { latex: F`c=(0,0,1)`, options: { color: GREEN, lineWidth: 6 } },
      { latex: F`\{pa+qb+rc\mid p,q,r\in[0,1]\}`, options: { color: BLUE, opacity: 0.35 } },
      { latex: F`\det(a,b,c)`, options: { color: BLACK, ...quiet } },
    ],
  },
  {
    // P(M ≤ a) = aⁿ。半分になるのは a = 2^(−1/n)
    label: '一様分布の最大値の分布関数と中央値',
    flat: true, openFolder: true, play: 'n',
    view: { dims: 3, half: 1, xy: [-0.1, 1.15, -0.1, 1.15] },
    items: [
      knob('n', 2, 1, 32, 1),
      { latex: F`G(x)=x^n\{0\le x\le1\}`, options: { color: BLUE, lineWidth: 3 } },
      { latex: F`(2^{-1/n},\frac12)`, options: dot(RED, 9) },
      { latex: F`y=\frac12`, options: { color: GRAY, opacity: 0.5 } },
    ],
  },
  {
    // 1/3 + 2/(3n) → 1/3
    label: '対角線に確率が集中する同時分布（区間の細分）',
    flat: true, openFolder: true,
    view: { dims: 3, half: 10, xy: [-1, 21, -0.1, 1.1] },
    aspect: 12,
    items: [
      { latex: F`\{(n,\frac13+\frac2{3n})\mid n\in\{1,\ldots,20\}\}`, options: dot(BLUE, 7) },
      { latex: F`y=\frac13`, options: { color: RED, lineWidth: 2 } },
    ],
  },
  {
    // 整数の時刻では一致、半分ずらすと符号が逆
    label: '標本化とエイリアシング（標本時刻のずれ）',
    flat: true, openFolder: true, play: 'h',
    view: { dims: 3, half: 1.6, xy: [-1.5, 8.2, -1.5, 1.5] },
    items: [
      knob('h', 0, 0, 0.5, 0.05),
      { latex: F`a(t)=\cos(\frac{6\pi t}{16})`, options: { ...hidden } },
      { latex: F`b(t)=\cos(\frac{26\pi t}{16})`, options: { ...hidden } },
      { latex: F`y=a(x)\{x\ge2\}`, options: { color: ORANGE, lineWidth: 2.5 } },
      { latex: F`y=b(x)\{x\ge2\}`, options: { color: BLUE, opacity: 0.45 } },
      { latex: F`\{(j+h,b(j+h))\mid j\in\{2,\ldots,7\}\}`, options: dot(BLACK, 6) },
      { latex: F`\{(a(j+h),b(j+h))\mid j\in\{0,\ldots,15\}\}`, options: dot(RED, 7) },
    ],
  },
  {
    // (x + y − 1)²: 向き (1, −1) では 0 のまま、向き (1, 1) では 4t²
    label: '最小点が直線をなす凸関数（(x + y − 1)²）',
    openFolder: true, play: 'a',
    view: { dims: 3, half: 1.8 },
    items: [
      { ...knob('a', 0.5, -0.8, 0.8, 0.05) },
      { latex: 'f(x,y)=(x+y-1)^2', options: { color: GRAY, opacity: 0.45 } },
      { latex: '(1+t,-t,f(1+t,-t))', options: { color: RED, lineWidth: 5, ranges: { t: ['-0.8', '0.8'] } } },
      { latex: '(1+t,t,f(1+t,t))', options: { color: BLUE, lineWidth: 5, ranges: { t: ['-0.8', '0.8'] } } },
      { latex: '(1+a,-a,f(1+a,-a))', options: dot(RED, 10) },
      { latex: '(1+a,a,f(1+a,a))', options: dot(BLUE, 10) },
    ],
  },
  {
    // 最大値は max(2, b)。b < 2 なら (1,0,0)、b > 2 なら (0,1,0)、b = 2 では辺の全部
    label: '線形計画法（正八面体の頂点と辺の最適解）',
    openFolder: true, play: 'b',
    view: { dims: 3, half: 1.4 },
    items: [
      knob('b', 1.5, 1, 3, 0.05),
      { latex: F`\lvert x\rvert+\lvert y\rvert+\lvert z\rvert\le1`, options: { color: BLUE, opacity: 0.5 } },
      { latex: F`2x+by+z=\max(2,b)`, options: { color: PURPLE, opacity: 0.4 } },
      { latex: F`\max(2,b)`, options: { color: BLACK, ...quiet } },
    ],
  },
  {
    // f(1, 1 + t) = 25t²、いちばん低いのは (1, 1) の 1 点
    label: 'ローゼンブロック関数（放物線に沿う谷の断面）',
    openFolder: true, play: 'a',
    view: { dims: 3, half: 1.2, xy: [-0.2, 1.8, -0.2, 1.8] },
    items: [
      knob('a', 0.2, -0.2, 0.2, 0.01),
      { latex: 'f(x,y)=25(y-x^2)^2+\\frac14(1-x)^2', options: { color: GRAY, opacity: 0.45 } },
      { latex: '(1,1+t,f(1,1+t))', options: { color: RED, lineWidth: 6, ranges: { t: ['-0.2', '0.2'] } } },
      { latex: '(t,t^2,f(t,t^2))', options: { color: GREEN, lineWidth: 4, ranges: { t: ['0', '1.3'] } } },
      { latex: '(1,1+a,f(1,1+a))', options: dot(RED, 10) },
      { latex: 'f(1,1+a)', options: { color: RED, ...quiet } },
    ],
  },
  {
    // 面積はいつも 1、右端の高さは n。a までの面積は aⁿ
    label: '各点収束と積分（n xⁿ⁻¹ の面積の集中）',
    flat: true, openFolder: true, play: 'n',
    view: { dims: 3, half: 5, xy: [-0.1, 1.2, -0.6, 13] },
    aspect: 0.095,
    items: [
      knob('n', 3, 1, 12, 1),
      { latex: F`f(x)=nx^{n-1}\{0\le x\le1\}`, options: { color: BLUE, lineWidth: 3 } },
      { latex: F`0\le y\le f(x)\{0\le x\le0.8\}`, options: { color: ORANGE, opacity: 0.4 } },
      { latex: F`\int_0^1nx^{n-1}\,dx`, options: { color: BLUE, ...quiet } },
      { latex: F`\int_0^{0.8}nx^{n-1}\,dx`, options: { color: ORANGE, ...quiet } },
    ],
  },
  {
    // どちらも 2^(−n)
    label: '二項定理と桁落ち（(1 − x)ⁿ の展開）',
    flat: true, openFolder: true, play: 'n',
    view: { dims: 3, half: 1, xy: [-0.1, 2.1, -1.15, 1.15] },
    items: [
      knob('n', 5, 1, 12, 1),
      { latex: 'f(x)=(1-x)^n', options: { color: BLUE, lineWidth: 3 } },
      { latex: F`g(x)=\sum_{k=0}^n(-1)^k\binom nkx^k`, options: { ...hidden } },
      { latex: F`\{(\frac j{10},g(\frac j{10}))\mid j\in\{0,\ldots,20\}\}`, options: dot(ORANGE, 7) },
      { latex: F`\sum_{k=0}^{40}(-1)^k\binom{40}k2^{-k}`, options: { color: BLACK, ...quiet } },
      { latex: F`2^{-40}`, options: { color: BLUE, ...quiet } },
    ],
  },
  {
    // 差は (0.98, 0.98) → いちばん近い写しまで (0.02, 0.02)、距離 0.02√2
    label: '平坦トーラスの基本領域と 2 点の距離',
    flat: true, openFolder: true, play: 'a',
    view: { dims: 3, half: 1.6, xy: [-0.3, 2.3, -0.3, 2.3] },
    items: [
      knob('a', 0, 0, 1, 0.02),
      { latex: F`R(p)=p-\lfloor p-a\rfloor`, options: { ...hidden } },
      { latex: F`\{(R(0.9),R(0.9))\}`, options: dot(RED, 10) },
      { latex: F`\{(R(0.1),R(0.1))\}`, options: dot(BLUE, 10) },
      { latex: F`\max(\lvert x-a-\frac12\rvert,\lvert y-a-\frac12\rvert)=\frac12`, options: { color: GRAY, lineWidth: 2 } },
      { latex: F`\sqrt2\,\lvert R(0.9)-R(0.1)\rvert`, options: { color: BLACK, ...quiet } },
      { latex: F`\sqrt2\min(\lvert R(0.9)-R(0.1)\rvert,1-\lvert R(0.9)-R(0.1)\rvert)`, options: { color: RED, ...quiet } },
    ],
  },
  {
    // 頂点は eᵢ − (1/3)(1, 1, 1)。距離はどれも √2、重心は 0
    label: '正単体の頂点と距離行列（正三角形）',
    openFolder: true,
    view: { dims: 3, half: 1.1 },
    items: [
      { latex: F`p_i=e_i-\frac13(1,1,1),\quad 1\le i\le3`, options: dot(RED, 10) },
      { latex: 'x+y+z=0', options: { color: GRAY, opacity: 0.3 } },
      { latex: F`D_{ij}=\|p_i-p_j\|_2,\quad 1\le i,j\le3`, options: { ...hidden } },
      { latex: F`p_1+p_2+p_3`, options: { color: BLACK, ...quiet } },
    ],
  },
  {
    // どの道も長さ π、全部 (1,0,0) から (−1,0,0) へ
    label: '球面の対蹠点を結ぶ最短の測地線',
    openFolder: true, play: 'a',
    view: { dims: 3, half: 1.3 },
    items: [
      knob('a', 0.6, 0, 6.28, 0.04),
      { latex: 'x^2+y^2+z^2=1', options: { color: GRAY, opacity: 0.3 } },
      { latex: F`(\cos t,\cos a\sin t,\sin a\sin t)`, options: { color: RED, lineWidth: 7, ranges: { t: ['0', '\\pi'] } } },
      { latex: F`\{(1,0,0),(-1,0,0)\}`, options: dot(BLUE, 10) },
    ],
  },
  {
    // 平均のベクトルは n ≥ 2 で 0、長さの平均は 1
    label: '平均ベクトルと長さの平均（単位円の n 等分点）',
    flat: true, openFolder: true, play: 'n',
    view: { dims: 3, half: 1.5 },
    items: [
      knob('n', 5, 1, 12, 1),
      { latex: 'x^2+y^2=1', options: { color: GRAY, opacity: 0.6 } },
      { latex: F`\{(\cos\frac{2\pi j}n,\sin\frac{2\pi j}n)\mid j\in\{0,\ldots,n-1\}\}`, options: dot(BLUE, 9) },
      { latex: F`(\frac1n\sum_{j=0}^{n-1}\cos\frac{2\pi j}n,\frac1n\sum_{j=0}^{n-1}\sin\frac{2\pi j}n)`, options: { color: RED, lineWidth: 9 } },
      { latex: F`\frac1n\sum_{j=0}^{n-1}\sqrt{\cos^2\frac{2\pi j}n+\sin^2\frac{2\pi j}n}`, options: { color: BLACK, ...quiet } },
    ],
  },
  {
    // t(1,1,1)/3 が入るのは −1 ≤ t ≤ 1
    label: '極集合（立方体の極集合は正八面体）',
    openFolder: true, play: 's',
    view: { dims: 3, half: 1.4 },
    items: [
      knob('s', 0.6, -1.5, 1.5, 0.05),
      { latex: F`D=\{x\in\mathbb R^3\mid\forall y\in[-1,1]^3,\ x^\top y\le1\}`, options: { color: BLUE, opacity: 0.45 } },
      { latex: F`p=(\frac s3,\frac s3,\frac s3)`, options: dot(RED, 10) },
      { latex: F`p\in D`, options: { color: RED } },
    ],
  },
  {
    // (3/2)ⁿ
    label: 'n 重積分とフビニの定理（1 変数の積分の積）',
    openFolder: true, play: 'n', flat: true,
    view: { dims: 3, half: 6, xy: [0, 7, -1, 12] },
    items: [
      knob('n', 1, 1, 6, 1),
      { latex: F`f(x)=\prod_{i=1}^n(1+x_i)`, options: { ...hidden } },
      { latex: F`\{(k,(\frac32)^k)\mid k\in\{1,\ldots,6\}\}`, options: dot(BLUE, 6) },
      { latex: F`\left(n,\int_{[0,1]^n}f(x)\,dx\right)`, options: dot(RED, 11) },
    ],
  },
  {
    // 穴は 6 − m 個
    label: '単体複体の 1 次ベッチ数（三角形の追加）',
    openFolder: true, play: 'm', flat: true,
    view: { dims: 3, half: 2, xy: [-1.4, 1.4, -1.2, 1.2] },
    items: [
      knob('m', 0, 0, 6, 1),
      { latex: F`p_j=(\cos\frac{\pi j}3,\sin\frac{\pi j}3),\quad j=0,\ldots,6`, options: dot(BLACK, 6) },
      { latex: F`\bigcup_{j=0}^{5}[p_j,p_{j+1}]\cup\bigcup_{j=0}^{5}[0,p_j]\cup\bigcup_{j=0}^{m-1}\operatorname{conv}\{0,p_j,p_{j+1}\}`, options: { color: ORANGE, lineWidth: 3 } },
    ],
  },
]

/** 画面で打った行と同じ読み方（新しい行の印）にする */
const typed = (list: Sample[]): Sample[] => list.map((s) => ({
  ...s,
  items: s.items.map((it) => (it.param ? it : { ...it, options: { ...it.options, view: { ...it.options?.view, line: true } } })),
}))

export const NUMBERED: SampleGroup = { field: '式と計算', title: '有限個の点と離散の量', samples: typed(numbered) }
export const MEASURED: SampleGroup = { field: '解析', title: '1 つ動かして量を読む', samples: typed(measured) }
