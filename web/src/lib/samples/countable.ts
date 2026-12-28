// 欄「番号で決まる点と量」「1 つ動かして量を読む」: 番号 n・段 k・向きなどを 1 つ動かすと、答えが手で計算できる例。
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
    label: '1 つに見える点は、8 つの重なり — 赤は放物線の上の n 個の点。3 つ目の番号 k を高さにすると（青）、どの赤い点の上にも 8 つずつ点が並ぶ。上から見れば n 個、数えれば 8n 個',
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
    label: '選んだ数は、いつも鏡の向こうと同じ — 青は高さ ij/4、赤は高さ −ij/4 の点。a を増やすと、どちらも a² 個ずつ増え、上下に向かい合う 2 点の高さを足すと必ず 0',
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
    label: '足す範囲を広げると、対角線が 1 マスずつ点く — T は 3 つの番号が全部同じときだけ 1。3 つ目の番号を 1 から a まで足した表 M は、左上から a 個だけ対角に 1 が並び、a = 7 で単位行列になる',
    openFolder: true, play: 'a', flat: true,
    view: { dims: 3, half: 5, xy: [-1.5, 8, -8, 1.5] },
    items: [
      knob('a', 2, 1, 7, 1),
      { latex: F`T_{ijk}=\mathbf{1}_{i=j=k},\quad 1\le i,j,k\le7`, options: { ...hidden } },
      { latex: F`M_{ij}=\sum_{k=1}^aT_{ijk},\quad 1\le i,j\le7`, options: { color: BLUE } },
    ],
  },
  {
    // どの k の面も階数 1、k 枚目は 1 枚目の 1/k
    label: '同じ縞のまま、うすくなる表 — 値は i(−1)ʲ/k。k を進めても縞の並びは変わらず、どの数も 1 枚目のちょうど 1/k になる',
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
    label: '1 が偶数個の角だけを残すと、正四面体 — 立方体の 8 つの角のうち、座標の和が偶数の 4 つ（赤）。1 つの座標だけを変えると必ず外（青）へ出るので、残った角どうしは隣り合わず、どの 2 つも同じ距離 √2',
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
    label: '3 人の多数決の境目 — 立方体の角は 3 人の票。賛成が m 票の層（紫）を下から上げていくと、m = 1 では可決（赤）が 1 つも無く、m = 2 で全部が可決になる。可決の角は 8 つのうちちょうど半分',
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
    label: '大きくしても、階数は 2 のまま — 2ʲ + 3ʲ を斜めに並べた n 次の表。数はどんどん大きくなるのに、混ざっているのは 2 つの等比数列だけなので、階数は n = 2 から先ずっと 2。行列式は n = 3 から 0',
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
    label: 'まとめ方しだいで、針が消える — 8 個に 1 個だけ 1 になる並び（青）を、8 個ずつの組で 1 つの数にまとめる。組の先頭を取ると全部 0（橙）、平均だと 1/8（緑）、最大だと 1（赤）。先頭だけを見ると、針は 1 本も無いことになる',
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
    label: '輪に置いた 1 点の熱が、両側へ同じように広がる — 12 個の点を輪に並べ、1 か所だけを 1 にして、毎回まわりと 1 : 2 : 1 で混ぜる。段 k を進めると山は低く広くなるが、左右の高さはいつも同じで、合計は 1 のまま',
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
    label: '1 つずつ右へ送ると、8 回で元に戻る — 高さ 0〜7 の階段を、毎回 1 つ右へずらす（右端は左端へ）。段差が輪のように回り、k = 8 でうすい元の階段と全部重なる',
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
    label: '平均すると消える市松模様 — 1 と −1 の市松模様が、t を 1 進めるたびに裏返る。4 回分をただ平均すると全部 0 になって、何も無かったように見える。2 乗してから平均して平方根を取ると、どのマスも 1',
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
    label: '1 と 3 の間に、2 は無い — マスの印は、i + j が c 以上なら 3、ほかは 1。c を進めると斜めの境目が 1 段ずつ動く。印は種類の名前なので、境目をなめらかにつないで 2 を作ってはいけない',
    flat: true, openFolder: true, play: 'c',
    view: { dims: 3, half: 5, xy: [-1.5, 7, -7, 1.5] },
    items: [
      knob('c', 5, 0, 11, 1),
      { latex: F`L_{ij}=1+2\cdot\mathbf{1}_{i+j\ge c},\quad 0\le i,j\le5`, options: { color: BLUE } },
    ],
  },
  {
    // 1 つの箱は 1 × 2 × 4、体積 8
    label: '同じ個数でも、箱は縦長 — 各方向に n 個ずつ並べた箱の 1 つ 1 つが 1 : 2 : 4 の形。点の数は 3 方向とも同じ n なのに、全体は n × 2n × 4n の箱になる。体積は 8n³',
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
    label: '端の高さにだけ、答えがある — x₁ と x₂ は 0 か 1、y は 0 から 1 のどこでもよく、足して 1。y が途中の高さだと x₁ + x₂ が整数にならないので、答えは y = 0 の 2 点と y = 1 の 1 点だけ。紫の板を上げ下げしても、間には何も無い',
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
    label: '重なった n 個と、遠くの 1 個 — 原点に n 個の点が重なり、1 個だけ離れた (1, 2) にある（青）。n を増やすと、全部の平均（赤）は原点に吸い寄せられるが、離れた 1 個は動かない',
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
    label: 'みんなで動いても、差は動かない — 1 ずつ増える 3 つの数（青）に同じ数 a を足すと、3 つとも同じだけ上下する。隣どうしの差を並べた点 T（赤）は (1, 1) に止まったまま',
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
    label: '番号を入れ替えると、増える向きが変わる — 4 つの番号を桁に並べた数（1112 は番号 1, 1, 1, 2）の、1 番目と 4 番目の番号だけを動かした表。t = 1 で 2 つを入れ替えると、横に 1 ずつだった表が縦に 1 ずつになり、もう 1 回（t = 2）で元どおり',
    openFolder: true, play: 't', flat: true,
    view: { dims: 3, half: 3, xy: [-0.8, 8.4, -8.2, 0.8] },
    items: [
      knob('t', 0, 0, 2, 1),
      { latex: F`T_{ijkl}=1000i+100j+10k+l,\quad 1\le i,j,k,l\le7`, options: { ...hidden } },
      { latex: F`M_{il}=\begin{cases}T_{l11i}&t=1\\T_{i11l}&t\ne1\end{cases},\quad 1\le i,l\le7`, options: { color: BLUE } },
    ],
  },
  {
    // どの k でも c_j = 1/8
    label: '線は動くのに、平均は動かない — 8 行 8 列の表に、1 が斜めに 1 本。k を進めると線はずれていくが、どの列にも 1 がちょうど 1 つなので、列ごとの平均 c はいつも 1/8（赤は高さ 1 + c の点）',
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
    label: '半分だけ欠けた観測 — 奇数番だけ測れて、偶数番の値は無い（NA）。無い値は 0 とは別のもので、点は打たれない。n を増やしても、点は番号の半分だけ増える',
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
    label: '1 つずつ足して、全部そろえる道 — 点は {1, …, n} の部分集合 2ⁿ 個、矢印は元を 1 つ足すこと。いちばん下の空集合から上の全体まで、どの道も n 本。矢印は全部で n·2ⁿ⁻¹ 本',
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
    label: '隣どうしの入れ替えだけで、全部の並べ方へ — 点は n 個のものの並べ方、辺は隣り合う 2 つの入れ替え。n = 3 は六角形、n = 4 は 24 個の点が 36 本の辺でつながる。id から順番が全部逆の並べ方までは、最短で n(n−1)/2 本',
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
    label: '2 人組を、1 人だけ入れ替える — 点は n 人から選んだ 2 人組、辺は 1 人だけ違う組。n = 4 なら 6 個の組が 12 本の辺でつながり、どの組からも 4 本ずつ出る（正八面体と同じつながり方）',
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
    label: '鏡に 2 回映すと、元に戻る — 法線 (1, 1, 1) の面（灰）で矢印 e₁ を映す。k を 1 回ごとに増やすと、赤い矢印は面の反対側と元の場所を行き来する。1 回映すと行列式は −1、2 回で 1',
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
    label: '倒れていく箱の、符号のついた体積 — 2 本目の辺を e₂ から e₁ の方へ倒していく。体積は 1 − s で減り、s = 1 で辺が重なって潰れて 0、その先は裏返ってマイナスになる',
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
    label: 'いちばん大きい数は、1 に近づく — 0 から 1 の数を n 個でたらめに選んだときの最大値。青は最大値が x 以下になる確率 xⁿ、赤い点は確率がちょうど半分になる所。n を増やすと、赤い点は右端へ寄っていく',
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
    label: '細かくしても、消えない確率 — 3 回に 1 回は同じ数、残りは別々の数を引く。0 から 1 を n 個の区画に割って、2 つの数が同じ区画に入る確率（青）は 1/3 + 2/(3n)。区画をいくら細かくしても、0 ではなく 1/3（赤）で止まる',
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
    label: '速い波が、遅い波になりすます — 速い波（うすい青）と遅い波（橙）を、時刻 h, 1 + h, 2 + h, … で読む。h = 0 では 2 つの波の読みが全部同じで、赤い点は斜めの線 y = x に乗る。h = 1/2 では符号が全部逆で、線 y = −x に乗る',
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
    label: 'まっすぐな谷底 — f = (x + y − 1)² の面を、点 (1, 0) から 2 つの向きに歩く。赤は谷底に沿うのでずっと高さ 0。青は谷を横切るので 4t² で上がる。いちばん低い所は 1 点ではなく、1 本の線',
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
    label: '同点の瞬間だけ、答えが辺いっぱいに広がる — 八面体の中で 2x + by + z をいちばん大きくする点。紫の板が、ちょうど触れる高さ。b < 2 では角 (1, 0, 0)、b > 2 では角 (0, 1, 0) の 1 点で触れ、b = 2 のときだけ、2 つの角を結ぶ辺の全部で触れる',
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
    label: '曲がった谷を、まっすぐ横切る — 底が放物線 y = x² に沿って曲がった谷。底の点 (1, 1) から y の向きだけに動くと、高さはちょうど 25t²（赤）。t = ±0.2 で高さ 1 まで上がる。曲がった谷にも、切り方によってはきれいな放物線がある',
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
    label: '面積 1 のまま、右端に集まる山 — n xⁿ⁻¹ の下の面積はいつも 1。n を増やすと右端の高さは n まで伸び、ほかの所はどこも 0 に近づく。橙は、0 から a = 0.8 までにある面積 0.8ⁿ',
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
    label: '展開しても、同じ値 — (1 − x)ⁿ（青）と、それを展開した足し算（橙の点）。係数の大きさは n = 40 で 1000 億を超え、足し引きで打ち消し合って 2⁻⁴⁰ だけが残る。小数で足すと答えが丸めの誤差に埋もれるので、ここでは分数のまま足している',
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
    label: '切れ目を動かすと、隣どうしが離れて見える — 上下と左右がつながった四角の中の 2 点。すぐ隣（距離 0.2√2）なのに、四角の切れ目 a が 2 点の間に来ると、向かい合う角に分かれて描かれる。離れたのは絵だけで、つながった四角での距離は変わらない',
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
    label: 'どの 2 点も同じ距離 — 3 つの座標軸の先を、重心が原点に来るようにずらした 3 点。面 x + y + z = 0 の上の正三角形になり、距離の表は対角だけ 0、ほかは全部 √2。4 点・5 点でも、次元を増やせば同じことができる',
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
    label: '真裏へ行く近道は、いくらでもある — 球の上を (1, 0, 0) から真裏の (−1, 0, 0) へ。a を回すと道（赤）は扇のように動くのに、出発点と到着点は変わらず、長さはどれも π。真裏の点だけは、いちばん短い道が 1 本に決まらない',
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
    label: '矢印の平均は 0、長さの平均は 1 — 円の上に等しく並べた n 本の矢印。足して n で割ると打ち消し合って原点になる（n = 1 のときだけは残る）。長さを先に取ってから平均すれば、いつも 1。平均してから測るのと、測ってから平均するのは別のこと',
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
    label: '「どの y でも」が、八面体を作る — 立方体のどの点 y とも内積が 1 以下になる点 x を全部集めると、正八面体。対角に進む点 (s/3, s/3, s/3) は、s = 1 で面のまん中に着き、そこから先は外',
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
    label: '1 次元ふやすたびに、1.5 倍 — 0 から 1 の数を n 個使った積 (1 + x₁)(1 + x₂)…(1 + xₙ) を、全部の x で積分した値（赤）。変数が 1 つ増えるごとにちょうど 3/2 倍になり、(3/2)ᵏ の点（青）の上を進む',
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
    label: '三角形を 1 枚貼るたびに、穴が 1 つ減る — 六角形の輪と、中心へ向かう 6 本の線で、穴は 6 個。m を進めて三角形を 1 枚ずつ貼ると穴は 6 − m 個になり、m = 6 で穴の無い円板の形',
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

export const NUMBERED: SampleGroup = { field: '式と計算', title: '番号で決まる点と量', samples: typed(numbered) }
export const MEASURED: SampleGroup = { field: '解析', title: '1 つ動かして量を読む', samples: typed(measured) }
