// 構造の行 G=(ℤ/6ℤ,+)・X=(ℝ²,d)・P=(D,∼)・T=(X,O)・A=(G,X,·) のサンプル（文書 31 の LF6）
import { BLUE, GRAY, RED, knob } from '../live.ts'
import type { ViewSamples } from './index.ts'

export const SAMPLES: ViewSamples = {
  '対称性と群': [
    {
      label: '時計の足し算は、どこから何回足しても元の時刻に戻る — ▶ で、g 時間ずつ進む道をたどる。12 時間の時計で 5 時間ずつなら全部の時刻を通り、4 時間ずつだと 3 か所だけを回る。下の行は、g で戻るまでの回数',
      flat: true,
      view: { dims: 3, half: 4, xy: [-4.6, 4.6, -4, 4] },
      items: [
        knob('g', 5, 1, 11, 1),
        { latex: String.raw`G=\left(\mathbb{Z}/12\mathbb{Z},+\right)`, options: { view: { draw: 'graph', gens: 'g' } } },
        { latex: String.raw`\operatorname{ord}_G\left(g\right)`, options: { visible: false } },
        { latex: String.raw`\left\langle g\right\rangle_G`, options: { visible: false } },
      ],
    },
    {
      label: '掛け算では 0 が困る — 余りの掛け算の表。0 には何を掛けても 1 にならないので、囲んだ行が光る。n を動かして、n が素数のときだけ「0 以外なら割り算できる」（体になる）のを見る',
      flat: true,
      view: { dims: 3, half: 5, xy: [-2, 10, -10, 1.5] },
      items: [
        knob('n', 6, 2, 12, 1),
        { latex: String.raw`G=\left(\mathbb{Z}/n\mathbb{Z},\times\right)` },
        { latex: String.raw`F=\left(\mathbb{Z}/n\mathbb{Z},+,\times\right)`, options: { visible: false } },
      ],
    },
    {
      label: '四角形の回転と裏返しは、順番を変えると違う形になる — 点は 8 通りの動かし方（a は 90° 回す回数、s は裏返す回数）。▶ で「回して裏返す」をくり返す。下の行は、位置が入れ替わる 4 つの角と、裏返しだけで分けた剰余類',
      flat: true,
      view: { dims: 3, half: 3.4, xy: [-4, 4, -3.4, 3.4] },
      items: [
        { latex: String.raw`\left(a,s\right)\star\left(b,t\right)=\left(\operatorname{mod}\left(a+\left(-1\right)^sb,4\right),\operatorname{mod}\left(s+t,2\right)\right)`, options: { visible: false } },
        { latex: String.raw`D=\left(\left\{0,1,2,3\right\}\times\left\{0,1\right\},\star\right)`, options: { view: { draw: 'graph', gens: '(1,0),(0,1)' } } },
        { latex: String.raw`A=\left(D,\left\{0,1,2,3\right\},\left(\left(a,s\right),k\right)\mapsto\operatorname{mod}\left(a+\left(-1\right)^sk,4\right)\right)`, options: { visible: false } },
        { latex: String.raw`D/\left\{\left(0,0\right),\left(0,1\right)\right\}`, options: { visible: false } },
      ],
    },
  ],
  '点集合位相': [
    {
      label: '電車の距離で「近い所」を塗ると、丸くならない — 横の本線と、縦の支線しか通れない町。駅 (a, b) から距離 r までに行ける所は、支線を下りて残った分だけ本線に沿って広がるひし形と、その支線の上。r と駅を動かして、ひし形が現れる瞬間を探す',
      flat: true,
      view: { dims: 3, half: 4, xy: [-4.8, 4.8, -4, 4] },
      items: [
        knob('a', 1, -3, 3, 0.5),
        knob('b', 1, -3, 3, 0.5),
        knob('r', 2.5, 0.5, 4, 0.1),
        { latex: String.raw`d\left(p,q\right)=\begin{cases}\left|p_2-q_2\right|&p_1=q_1\\\left|p_2\right|+\left|p_1-q_1\right|+\left|q_2\right|&p_1\ne q_1\end{cases}`, options: { visible: false } },
        { latex: String.raw`X=\left(\mathbb{R}^2,d\right)`, options: { visible: false } },
        { latex: String.raw`B_X\left(\left(a,b\right),r\right)`, options: { color: BLUE } },
        { latex: String.raw`\left(a,b+rt\right)`, options: { color: RED, ranges: { t: ['-1', '1'] } } },
        { latex: String.raw`\left(a,b\right)`, options: { color: RED } },
        { latex: String.raw`y=0`, options: { color: GRAY } },
      ],
    },
    {
      label: '開集合の足りない族 — {1} と {2} が開いているなら、合わせた {1, 2} も開いていないといけない。破線が、足りない集合。O の行に {1, 2} を書き足すと、破線が消えて 3 つの条件がそろう',
      flat: true,
      view: { dims: 3, half: 3.2, xy: [-3.8, 4.6, -3.4, 3.4] },
      items: [
        { latex: String.raw`O=\left\{\varnothing,\left\{1\right\},\left\{2\right\},\left\{1,2,3\right\}\right\}`, options: { visible: false } },
        { latex: String.raw`T=\left(\left\{1,2,3\right\},O\right)` },
        { latex: String.raw`\forall U\in O\ \forall V\in O\ U\cup V\in O`, options: { visible: false } },
        { latex: String.raw`\forall U\in O\ \forall V\in O\ U\cap V\in O`, options: { visible: false } },
      ],
    },
  ],
  '関係と写像': [
    {
      label: '「近い」は、友達の友達まで続かない — 差が k 以下なら近い、と決めた 1 から 6 の数。1 と 2、2 と 3 は近いのに 1 と 3 は近くない（破線）。k を 0 か 5 にすると、同じ色の組にきれいに分かれる',
      flat: true,
      view: { dims: 3, half: 2.8, xy: [-3.3, 3.3, -2.8, 2.8] },
      items: [
        knob('k', 1, 0, 5, 1),
        { latex: String.raw`a\sim b\Leftrightarrow\left|a-b\right|\le k`, options: { visible: false } },
        { latex: String.raw`P=\left(\left\{1,2,3,4,5,6\right\},\sim\right)` },
      ],
    },
  ],
}
