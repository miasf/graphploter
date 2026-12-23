// 欄「関数や集合を渡す定義」（文書 29 の GA5。大分類「式と計算」）: 引数に関数・点・集合・関係・数列を取る定義。定義の行は 1 つで、渡すものを替えると
// 別の図・別の値になるのが見どころ。どの例も、定義の行を書き換えて試せる
import type { SampleGroup } from '../samples'

const BLUE = '#2d70b3'
const RED = '#c74440'
const GREEN = '#388c46'
const ORANGE = '#fa7e19'
const PURPLE = '#6042a6'
const GRAY = '#9a9aa2'

const slider = (min: number, max: number, step?: number) => ({
  slider: { min, max, complex: false, stack: false, ...(step ? { step, stepExpr: String(step) } : {}) },
})
const TAXI = String.raw`d\left(p,q\right)=\left|p_1-q_1\right|+\left|p_2-q_2\right|`
const USUAL = String.raw`m\left(p,q\right)=\left|p-q\right|`

export const GROUP: SampleGroup = {
  field: '式と計算',
  title: '関数や集合を渡す定義',
  samples: [
    {
      label: '距離を渡すと、円の形が変わる — B(d, c, r) は「c から距離 r より近い点」。いつもの距離なら円、縦と横に歩く距離ならひし形、大きいほうだけを見る距離なら正方形（s を ▶）',
      flat: true,
      openFolder: true,
      play: 's',
      view: { dims: 3, half: 6, xy: [-7, 7, -3.5, 3.5] },
      items: [
        { latex: 's=1.5', param: 's', options: slider(0.2, 2.4) },
        { latex: String.raw`B\left(d,c,r\right)=\left\{p\mid d\left(p,c\right)<r\right\}` },
        { latex: USUAL, options: { visible: false } },
        { latex: TAXI },
        { latex: String.raw`k\left(p,q\right)=\max\left(\left|p_1-q_1\right|,\left|p_2-q_2\right|\right)` },
        { latex: String.raw`B\left(m,\left(-4.5,0\right),s\right)`, options: { color: BLUE, opacity: 0.35 } },
        { latex: String.raw`B\left(d,\left(0,0\right),s\right)`, options: { color: RED, opacity: 0.35 } },
        { latex: String.raw`B\left(k,\left(4.5,0\right),s\right)`, options: { color: GREEN, opacity: 0.35 } },
      ],
    },
    {
      label: '2 つの点から同じ距離の線 — 同じ定義 L(d, a, b) に、いつもの距離（青）と、縦と横に歩く距離（赤）を渡す。青はまっすぐ、赤は折れ曲がる（h を ▶）',
      flat: true,
      openFolder: true,
      play: 'h',
      view: { dims: 3, half: 4 },
      items: [
        { latex: 'h=1', param: 'h', options: slider(-1.8, 1.8) },
        { latex: String.raw`L\left(d,a,b\right)=\left\{p\mid d\left(p,a\right)=d\left(p,b\right)\right\}` },
        { latex: USUAL, options: { visible: false } },
        { latex: TAXI },
        { latex: String.raw`L\left(m,\left(-2,-h\right),\left(2,h\right)\right)`, options: { color: BLUE } },
        { latex: String.raw`L\left(d,\left(-2,-h\right),\left(2,h\right)\right)`, options: { color: RED } },
        { latex: String.raw`\left(\left[-2,2\right],\left[-h,h\right]\right)`, options: { color: GRAY } },
      ],
    },
    {
      label: '関数を渡すと関数が返る D(f)(x) — 幅 h の傾き。sin を渡すと cos（灰色）に、もう一度かけると −sin に近づく（h を小さく）',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 4, xy: [-6.5, 6.5, -2.2, 2.2] },
      items: [
        { latex: 'h=1', param: 'h', options: slider(0.05, 2) },
        { latex: String.raw`D\left(f\right)\left(x\right)=\frac{f\left(x+h\right)-f\left(x\right)}{h}` },
        { latex: String.raw`y=\cos x`, options: { color: GRAY } },
        { latex: String.raw`y=D\left(\sin\right)\left(x\right)`, options: { color: BLUE } },
        { latex: String.raw`y=D\left(D\left(\sin\right)\right)\left(x\right)`, options: { color: RED } },
      ],
    },
    {
      label: 'ニュートン法を 1 つの定義に — N(f)(x) は、f の接線が 0 になる所。g(x) = x² − 2 を渡して 1 から始めると、3 回で √2 と小数 5 桁まで合う（N のグラフは y = x と √2 で交わる）',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 4, xy: [-1, 5, -1, 5] },
      items: [
        { latex: String.raw`N\left(f\right)\left(x\right)=x-\frac{f\left(x\right)}{f'\left(x\right)}` },
        { latex: String.raw`g\left(x\right)=x^2-2` },
        { latex: String.raw`y=g\left(x\right)`, options: { color: GRAY } },
        { latex: String.raw`y=x`, options: { color: GRAY } },
        { latex: String.raw`y=N\left(g\right)\left(x\right)\left\{x>0\right\}`, options: { color: BLUE } },
        { latex: String.raw`N\left(g\right)\left(N\left(g\right)\left(N\left(g\right)\left(1\right)\right)\right)`, options: { color: RED } },
      ],
    },
    {
      label: '動かない点を集める P(f) = {x | f(x) = x} — g を渡すと 2 個、2 回かける g∘g を渡すと、入れ替わる 2 点が増えて 4 個（c を ▶。−3/4 で増える）',
      flat: true,
      openFolder: true,
      play: 'c',
      view: { dims: 3, half: 2.5 },
      items: [
        { latex: 'c=-1.2', param: 'c', options: slider(-1.8, 0.2) },
        { latex: String.raw`g\left(x\right)=x^2+c` },
        { latex: String.raw`P\left(f\right)=\left\{x\mid f\left(x\right)=x\right\}` },
        { latex: 'y=x', options: { color: GRAY } },
        { latex: String.raw`y=g\left(g\left(x\right)\right)`, options: { color: ORANGE } },
        { latex: String.raw`P\left(g\circ g\right)`, options: { color: ORANGE } },
        { latex: String.raw`P\left(g\right)`, options: { color: PURPLE } },
      ],
    },
    {
      label: '逆像を取る P(f, S) — 値が S に入る x の全部。y = x² と S = [1, a] なら、左右 2 本の区間になる（a を ▶）',
      flat: true,
      openFolder: true,
      play: 'a',
      view: { dims: 3, half: 3, xy: [-3, 3, -1, 5] },
      items: [
        { latex: 'a=3', param: 'a', options: slider(1, 4.5) },
        { latex: String.raw`P\left(f,S\right)=\left\{x\mid f\left(x\right)\in S\right\}` },
        { latex: String.raw`g\left(x\right)=x^2` },
        { latex: String.raw`y=g\left(x\right)`, options: { color: GRAY } },
        { latex: String.raw`P\left(g,\left[1,a\right]\right)`, options: { color: RED, lineWidth: 8 } },
      ],
    },
    {
      label: '集合の縁だけを取り出す F(S) = S の閉包 ∖ S — 縁の無い円板からは円が、片側だけ縁のある輪からは、欠けているほうの円が出る',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 5, xy: [-6, 6, -3, 3] },
      items: [
        { latex: String.raw`F\left(S\right)=\overline{S}\setminus S` },
        { latex: String.raw`A=\left\{\left(x,y\right)\mid\left(x+3\right)^2+y^2<4\right\}`, options: { color: GRAY, opacity: 0.25 } },
        { latex: String.raw`C=\left\{\left(x,y\right)\mid1<\left(x-3\right)^2+y^2\le4\right\}`, options: { color: GRAY, opacity: 0.25 } },
        { latex: String.raw`F\left(A\right)`, options: { color: RED } },
        { latex: String.raw`F\left(C\right)`, options: { color: BLUE } },
      ],
    },
    {
      label: 'グラフをならす M(f)(x) — まわりの幅 h の平均。とがった |x| の角が丸くなり、h を大きくするほどなだらかになる（h を ▶）',
      flat: true,
      openFolder: true,
      play: 'h',
      view: { dims: 3, half: 3, xy: [-3, 3, -1, 4] },
      items: [
        { latex: 'h=0.8', param: 'h', options: slider(0.05, 2) },
        { latex: String.raw`M\left(f\right)\left(x\right)=\frac{1}{2h}\int_{x-h}^{x+h}f\left(t\right)\,dt` },
        { latex: String.raw`g\left(x\right)=\left|x\right|` },
        { latex: String.raw`y=g\left(x\right)`, options: { color: GRAY } },
        { latex: String.raw`y=M\left(g\right)\left(x\right)`, options: { color: BLUE } },
      ],
    },
    {
      label: 'かける順番の差 K(a, b)(x) = a(b(x)) − b(a(x)) — 2 乗と「1 を足す」では 2x が残る。順番を替えても同じなら 0（「1 を足す」と「2 を足す」は 0）',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 4 },
      items: [
        { latex: String.raw`K\left(a,b\right)\left(x\right)=a\left(b\left(x\right)\right)-b\left(a\left(x\right)\right)` },
        { latex: String.raw`f\left(x\right)=x^2` },
        { latex: String.raw`g\left(x\right)=x+1` },
        { latex: String.raw`y=K\left(f,g\right)\left(x\right)`, options: { color: RED } },
        { latex: String.raw`y=K\left(x\mapsto x+2,g\right)\left(x\right)`, options: { color: BLUE } },
        { latex: String.raw`K\left(f,g\right)\left(3\right)`, options: { color: RED } },
      ],
    },
    {
      label: '数列を渡す — 和 S(a, N) と、となりとの差 D(a)(n)。平方数の差は奇数で、その差はいつも 2。奇数を足すと平方数に戻る',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 5, xy: [-0.8, 7.2, -4, 54] },
      aspect: 0.12,
      items: [
        { latex: 'b_n=n^2', options: { color: GRAY } },
        { latex: String.raw`S\left(a,N\right)=\sum_{k=1}^{N}a_k` },
        { latex: String.raw`D\left(a\right)\left(n\right)=a_{n+1}-a_n` },
        { latex: String.raw`\left(\left[1,2,\ldots,7\right],D\left(b\right)\left(\left[1,2,\ldots,7\right]\right)\right)`, options: { color: BLUE } },
        { latex: String.raw`\left(\left[1,2,\ldots,7\right],D\left(D\left(b\right)\right)\left(\left[1,2,\ldots,7\right]\right)\right)`, options: { color: GREEN } },
        { latex: String.raw`D\left(b\right)\left(3\right)`, options: { color: BLUE } },
        { latex: String.raw`D\left(D\left(b\right)\right)\left(3\right)`, options: { color: GREEN } },
        { latex: String.raw`1+S\left(D\left(b\right),3\right)`, options: { color: RED } },
      ],
    },
    {
      label: '空間の球も、距離しだい — 同じ B(d, c, r) に空間の点を渡すと立体に。いつもの距離なら球、3 方向に歩く距離なら正八面体',
      openFolder: true,
      view: { dims: 3, half: 4 },
      items: [
        { latex: String.raw`B\left(d,c,r\right)=\left\{p\mid d\left(p,c\right)\le r\right\}` },
        { latex: USUAL, options: { visible: false } },
        { latex: String.raw`d\left(p,q\right)=\left|p_1-q_1\right|+\left|p_2-q_2\right|+\left|p_3-q_3\right|` },
        { latex: String.raw`B\left(m,\left(-2,0,0\right),1.8\right)`, options: { color: BLUE } },
        { latex: String.raw`B\left(d,\left(2,0,0\right),1.8\right)`, options: { color: RED } },
      ],
    },
  ],
}
