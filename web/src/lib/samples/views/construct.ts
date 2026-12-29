// 点の計算の作図のサンプル（文書 33 の TS5）。欄の題名（samples.ts の SAMPLE_GROUPS の title）ごとに書くと、その欄の終わりに足される。
// 途中の点と補助線は view の build（計算エンジンの側は core/src/views/construct.rs）
import type { ViewSamples } from './index.ts'

const BLUE = '#2d70b3'
const RED = '#c74440'
const GREEN = '#388c46'
const PURPLE = '#6042a6'
const BLACK = '#000000'

const slider = (min: number, max: number) => ({ slider: { min, max, complex: false, stack: false } })
const R = String.raw
const build = { build: true }

export const SAMPLES: ViewSamples = {
  '関数や集合を渡す定義': [
    {
      label: '三角形の重心と垂線の足（命令と定義式の比較）',
      flat: true,
      view: { dims: 3, half: 6, xy: [-7.5, 7.5, -4, 4.5] },
      items: [
        { latex: 'a=-5.5', param: 'a', options: slider(-7, -1) },
        { latex: 'b=3.2', param: 'b', options: slider(1, 4) },
        { latex: R`A=\left(a,b\right)`, options: { visible: false } },
        { latex: R`B=\left(-6.5,-2\right)`, options: { visible: false } },
        { latex: R`C=\left(-1,-2\right)`, options: { visible: false } },
        { latex: R`\operatorname{centroid}\left(A,B,C\right)`, options: { color: BLUE, view: build } },
        { latex: R`\operatorname{foot}\left(A,B,C\right)`, options: { color: GREEN, view: build } },
        { latex: R`\operatorname{mid}\left(\operatorname{mid}\left(A,B\right),C\right)`, options: { color: RED, view: build } },
        { latex: R`P=\left(a+7.5,b\right)`, options: { visible: false } },
        { latex: R`Q=\left(1,-2\right)`, options: { visible: false } },
        { latex: R`R=\left(6.5,-2\right)`, options: { visible: false } },
        { latex: R`M\left(U,V\right)=\frac{U+V}{2}`, options: { visible: false } },
        { latex: R`\frac{P+Q+R}{3}`, options: { color: BLUE, view: build } },
        { latex: R`Q+\frac{\left(P-Q\right)\cdot\left(R-Q\right)}{\left(R-Q\right)\cdot\left(R-Q\right)}\left(R-Q\right)`, options: { color: GREEN, view: build } },
        { latex: R`M\left(M\left(P,Q\right),R\right)`, options: { color: RED, view: build } },
        { latex: R`\left(a,b\right)`, options: { color: BLACK } },
      ],
    },
    {
      label: '3次ベジェ曲線（ド・カステリョのアルゴリズム）',
      flat: true,
      view: { dims: 3, half: 4, xy: [-4.5, 5, -2.6, 3.6] },
      play: 's',
      items: [
        { latex: 's=0.4', param: 's', options: slider(0, 1) },
        { latex: 'h=-2', param: 'h', options: slider(-2.4, 3) },
        { latex: R`A=\left(-4,h\right)`, options: { visible: false } },
        { latex: R`B=\left(-2.5,3\right)`, options: { visible: false } },
        { latex: R`C=\left(3,3\right)`, options: { visible: false } },
        { latex: R`E=\left(4,-2\right)`, options: { visible: false } },
        { latex: R`D\left(P,Q\right)=\left(1-s\right)P+sQ`, options: { visible: false } },
        { latex: R`F\left(P,Q,R\right)=D\left(D\left(P,Q\right),D\left(Q,R\right)\right)`, options: { visible: false } },
        { latex: R`X=D\left(F\left(A,B,C\right),F\left(B,C,E\right)\right)`, options: { visible: false } },
        { latex: 'X', options: { color: RED, view: build } },
        { latex: R`\left(-4,h\right)`, options: { color: BLACK } },
        { latex: R`\operatorname{locus}\left(X,s,0,1\right)`, options: { color: BLUE, locusTrail: false, locusConstruction: false } },
      ],
    },
    {
      label: '四面体の重心（面の重心と頂点を結ぶ線分の内分）',
      flat: false,
      view: { dims: 3, half: 3.2 },
      items: [
        { latex: 'h=2.6', param: 'h', options: slider(0, 3) },
        { latex: R`A=\left(-2,-1.5,-2\right)`, options: { visible: false } },
        { latex: R`B=\left(2.4,-1.2,-2\right)`, options: { visible: false } },
        { latex: R`C=\left(1,2.4,-2\right)`, options: { visible: false } },
        { latex: R`K=\left(0.6,0.2,h\right)`, options: { visible: false } },
        { latex: R`T\left(P,Q,R\right)=\frac{P+Q+R}{3}`, options: { visible: false } },
        { latex: R`S\left(P,Q,m,n\right)=\frac{nP+mQ}{m+n}`, options: { visible: false } },
        { latex: R`\left(0.6,0.2,h\right)`, options: { color: BLACK } },
        { latex: R`S\left(T\left(A,B,C\right),K,1,3\right)`, options: { color: RED, view: build } },
        { latex: R`\frac{A+B+C+K}{4}`, options: { color: PURPLE, view: { build: true, buildtags: false } } },
      ],
    },
  ],
}
