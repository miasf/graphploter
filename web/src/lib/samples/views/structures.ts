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
      label: '余りが同じ数を 1 つの仲間 [a] にして、仲間のまま計算する — n = 4 では、2 乗した仲間は [0] か [1] しか出てこない。n を動かすと、仲間は斜めの線の束になって、成り立つ文も変わる',
      flat: true,
      view: { dims: 3, half: 8, xy: [-8, 8, -8, 8] },
      items: [
        knob('n', 4, 2, 12, 1),
        { latex: String.raw`x\sim y\iff x\equiv y\pmod{n}`, options: { color: BLUE } },
        { latex: String.raw`\left[3\right]+\left[2\right]=\left[1\right]` },
        { latex: String.raw`\forall a\in\mathbb{Z},\ \left[a\right]^2=\left[0\right]\lor\left[a\right]^2=\left[1\right]` },
        { latex: String.raw`\exists a\in\mathbb{Z},\ \left[3\right]\left[a\right]=\left[1\right]` },
      ],
    },
    {
      label: '掛け算では 0 が困る — 余りの掛け算の表。0 には何を掛けても 1 にならないので、囲んだ行が光る。n を動かして、n が素数のときだけ「0 以外なら割り算できる」（体になる）のを見る',
      flat: true,
      view: { dims: 3, half: 5, xy: [-2, 10, -10, 1.5] },
      items: [
        knob('n', 6, 2, 12, 1),
        { latex: String.raw`G=\left(\mathbb{Z}/n\mathbb{Z},\times\right)` },
        { latex: String.raw`F=\left(\mathbb{Z}/n\mathbb{Z},+,\times\right)`, options: { view: { draw: 'none' } } },
      ],
    },
    {
      label: '四角形の回転と裏返しは、順番を変えると違う形になる — 点は 8 通りの動かし方（a は 90° 回す回数、s は裏返す回数）。▶ で「回して裏返す」をくり返す。下の行は、位置が入れ替わる 4 つの角と、裏返しだけで分けた剰余類',
      flat: true,
      view: { dims: 3, half: 3.4, xy: [-4, 4, -3.4, 3.4] },
      items: [
        { latex: String.raw`\left(a,s\right)\star\left(b,t\right)=\left(\operatorname{mod}\left(a+\left(-1\right)^sb,4\right),\operatorname{mod}\left(s+t,2\right)\right)`, options: { visible: false } },
        { latex: String.raw`D=\left(\left\{0,1,2,3\right\}\times\left\{0,1\right\},\star\right)`, options: { view: { draw: 'graph', gens: '(1,0),(0,1)' } } },
        { latex: String.raw`A=\left(D,\left\{0,1,2,3\right\},\left(\left(a,s\right),k\right)\mapsto\operatorname{mod}\left(a+\left(-1\right)^sk,4\right)\right)`, options: { view: { draw: 'none' } } },
        { latex: String.raw`D/\left\{\left(0,0\right),\left(0,1\right)\right\}`, options: { visible: false } },
      ],
    },
    {
      label: '同じ記号の「かけ算」を、2 つの世界で別々に決める — G では 4 で割った余りの足し算、H では 5 で割った余りのかけ算。3 ⋆ 3 は、G では 2、H では 4。表の色の並び方は違うのに、どちらも同じ形の群',
      flat: true,
      view: { dims: 3, half: 5, xy: [-1.8, 9.8, -7, 1.5] },
      items: [
        { latex: String.raw`G=\left\{0,1,2,3\right\}`, options: { visible: false } },
        { latex: String.raw`H=\left\{1,2,3,4\right\}`, options: { visible: false } },
        { latex: String.raw`\star_{G}:G\times G\to G,\ \left(x,y\right)\mapsto\operatorname{mod}\left(x+y,4\right)` },
        { latex: String.raw`\star_{H}:H\times H\to H,\ \left(x,y\right)\mapsto\operatorname{mod}\left(xy,5\right)` },
        { latex: String.raw`3\star_{G}3=2` },
        { latex: String.raw`3\star_{H}3=4` },
        { latex: String.raw`3\star_{G}3=3\star_{H}3` },
        { latex: String.raw`M=\left(H,\star_{H}\right)` },
      ],
    },
    {
      label: '「大きい方」を足し算、「足す」をかけ算と呼ぶ — 2 次式が、折れ線になる。角の場所が、この世界の「解」。c を動かすと真ん中の辺が沈んで、2 つの角が 1 つに重なる',
      flat: true,
      view: { dims: 3, half: 5, xy: [-5, 5, -2, 8] },
      items: [
        knob('c', 2, -2, 4, 0.1),
        { latex: String.raw`a\oplus b=\max\left(a,b\right)` },
        { latex: String.raw`a\otimes b=a+b` },
        { latex: String.raw`y=x\otimes x\oplus c\otimes x\oplus1`, options: { color: BLUE } },
        { latex: String.raw`2\otimes\left(3\oplus4\right)=2\otimes3\oplus2\otimes4` },
        { latex: String.raw`2\oplus\left(1\otimes1\right)=\left(2\oplus1\right)\otimes\left(2\oplus1\right)` },
      ],
    },
    {
      label: '1 つの数を除くだけで、群になる — x ⋆ y = x + y + xy の「打ち消す相手」を式で出す。−1 にだけ相手がいない。明るい曲線は x ⋆ y = 0、つまり打ち消し合う 2 つの数。x = −1 の所だけ、曲線が通らない。等高線は、細い線の y = x で折り返しても同じ形（交換できる）',
      flat: true,
      view: { dims: 3, half: 5, xy: [-6, 4, -6, 4] },
      items: [
        { latex: String.raw`x\star y=x+y+xy` },
        { latex: String.raw`\left(\mathbb{R},\star\right)`, options: { color: BLUE } },
        { latex: String.raw`\left(\mathbb{R}\setminus\left\{-1\right\},\star\right)`, options: { view: { draw: 'none' } } },
        { latex: String.raw`3^{\star\left(-1\right)}`, options: { visible: false } },
        { latex: String.raw`3\star3^{\star\left(-1\right)}=0`, options: { visible: false } },
      ],
    },
    {
      label: '光の速さを超えない足し算 — 速さどうしを、光の速さを 1 とする決まりで足す。0.9 と 0.9 を足しても 1 に届かない。−1 と 1 の間の数は、この足し算で群になる。v を動かすと、曲線の両端は (−1, −1) と (1, 1) から離れない',
      flat: true,
      view: { dims: 3, half: 1.5, xy: [-1.5, 1.5, -1.5, 1.5] },
      items: [
        knob('v', 0.5, -0.95, 0.95, 0.05),
        { latex: String.raw`x\oplus y=\frac{x+y}{1+xy}` },
        { latex: String.raw`M=\left(\left(-1,1\right),\oplus\right)`, options: { view: { line: true, draw: 'none' } } },
        { latex: String.raw`y=x\oplus v\left\{-1<x<1\right\}`, options: { color: BLUE } },
        { latex: String.raw`0.9\oplus0.9` },
      ],
    },
    {
      label: '見方を変えると、ただの足し算 — x ⋆ y は「3 乗して足して、3 乗根」。上の数直線の 2 つの点をつかんで動かすと、下（3 乗の目盛り）では、矢印をつぎ足すだけの足し算になっている。だから、かっこの付け方も順番も関係ない',
      flat: true,
      view: { dims: 3, half: 5, xy: [-5, 5, -3.6, 3.6] },
      items: [
        { latex: String.raw`x\star y=\sqrt[3]{x^3+y^3}` },
        { latex: String.raw`M=\left(\mathbb{R},\star\right)`, options: { color: BLUE, view: { draw: 'line', opa: '1.6', opb: '2' } } },
        { latex: String.raw`\left(1\star2\right)\star3=1\star\left(2\star3\right)` },
        { latex: String.raw`1^{\star8}`, options: { visible: false } },
      ],
    },
    {
      label: '計算の式は書かずに、決まりを 3 つだけ — それでも e ⋆ a = a は必ず出てくる。a ⋆ b = b ⋆ a は出てこない: 3 つとも守るのに、順番で値が変わる表がある（元は 6 個。これより小さい表では見つからない）。囲んだ 2 つの升が、入れ替えて違った所',
      flat: true,
      view: { dims: 3, half: 4.2, xy: [-1.6, 7, -6.8, 1.4] },
      items: [
        { latex: String.raw`\left(a\star b\right)\star c=a\star\left(b\star c\right)`, options: { view: { draw: 'none' } } },
        { latex: String.raw`a\star e=a` },
        { latex: String.raw`a\star a^{-1}=e` },
        { latex: String.raw`e\star a=a` },
        { latex: String.raw`a\star b=b\star a`, options: { color: BLUE } },
      ],
    },
    {
      label: 'かっこを付け替えてよい、という決まり 1 つだけの世界 — 元が 2 つなら、できる表は 5 通り。3 つなら 24 通り、4 つなら 188 通りにふえる。下の行で決まりを足すと、残る表の数が減る（「この行も公理にする」を押す）',
      flat: true,
      view: { dims: 3, half: 8, xy: [-2.6, 15.4, -6, 4] },
      items: [
        { latex: String.raw`\left(a\star b\right)\star c=a\star\left(b\star c\right)`, options: { view: { size: '2' } } },
        { latex: String.raw`a\star b=b\star a`, options: { view: { draw: 'none' } } },
        { latex: String.raw`a\star a=a`, options: { view: { draw: 'none' } } },
      ],
    },
    {
      label: '2 つの関数を混ぜる演算 — u の一部と v の一部を掛けて、分け方の全部で足す。u ⋆ v の曲線は、混ぜる順番を変えても同じ。定数 1 を混ぜると、面積をためていく曲線になる。k を動かして、v の形を変える',
      flat: true,
      view: { dims: 3, half: 5, xy: [-1, 7, -3, 5] },
      items: [
        knob('k', 3, 0, 5, 0.5),
        { latex: String.raw`f\star g=\int_0^xf\left(t\right)g\left(x-t\right)\,dt`, options: { visible: false } },
        { latex: String.raw`u\left(x\right)=1`, options: { color: GRAY } },
        { latex: String.raw`v\left(x\right)=k-x`, options: { color: BLUE } },
        { latex: String.raw`h=u\star v`, options: { color: RED } },
        { latex: String.raw`u\star v=v\star u` },
        { latex: String.raw`h\left(2\right)`, options: { visible: false } },
      ],
    },
    {
      label: '拡大してからずらす、を 1 つのかけ算に — (a, b) は「a 倍して b ずらす」。2 つを続けた動きも同じ形になるので、組どうしの ⋆ が決まる。順番を変えると着く所が違うのに、3 つ続けたときのかっこは要らない',
      flat: true,
      view: { dims: 3, half: 6, xy: [-1, 10, -1, 11] },
      items: [
        knob('s', 1, -3, 5, 0.5),
        { latex: String.raw`\left(a,b\right)\star\left(c,d\right)=\left(ac,ad+b\right)` },
        { latex: String.raw`u=\left(2,s\right)`, options: { color: BLUE } },
        { latex: String.raw`v=\left(3,4\right)`, options: { color: GRAY } },
        { latex: String.raw`u\star v`, options: { color: RED } },
        { latex: String.raw`v\star u` },
        { latex: String.raw`\left(u\star v\right)\star u=u\star\left(v\star u\right)` },
        { latex: String.raw`u\star v=v\star u` },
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
        { latex: String.raw`X=\left(\mathbb{R}^2,d\right)` },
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
