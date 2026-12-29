// 平面の上の時間発展のサンプル（文書 25 の FV15）。欄の題名（samples.ts の SAMPLE_GROUPS の title）ごとに書くと、その欄の終わりに足される。
// 板の冷え方（縁の決まりの違い）、膜の揺れと壁での跳ね返り（3D の面）、2 つの物質が作るまだら模様（連立）。題名は自分たちの言葉で。
// 計算する範囲と時間は行に書いてある（どの表示範囲で足しても同じ解になる）
import type { ViewSamples } from './index.ts'

const slider = (min: number, max: number, step: number) => ({ slider: { min, max, step, complex: false, stack: false } })

const RED = '#c74440'
const BLUE = '#2d70b3'
const GREEN = '#388c46'

export const SAMPLES: ViewSamples = {
  '偏微分方程式の解': [
    {
      label: '長方形板の熱方程式（2 種類の境界条件）',
      flat: true,
      view: { dims: 3, half: 1.8, xy: [-0.3, 3.3, -0.3, 2.3] },
      items: [
        { latex: 'a=1', param: 'a', options: slider(0.3, 2.7, 0.1) },
        {
          latex: String.raw`u_t=\Delta u,u\left(x,y,0\right)=4e^{-4\left(x-a\right)^2-4\left(y-0.6\right)^2},u\left(0,y,t\right)=0,u\left(3,y,t\right)=0,u\left(x,2,t\right)=0,u_y\left(x,0,t\right)=0,0\le t\le0.4`,
          options: { color: RED },
        },
      ],
    },
    {
      label: '正方形の膜の波動方程式（固定端での反射）',
      flat: false,
      view: { dims: 3, half: 2.4 },
      items: [
        { latex: 'a=0.7', param: 'a', options: slider(-1.5, 1.5, 0.1) },
        { latex: 'c=1', param: 'c', options: slider(0.5, 2, 0.1) },
        {
          latex: String.raw`u_{tt}=c^2\Delta u,u\left(x,y,0\right)=2.2e^{-8\left(x-a\right)^2-8\left(y-0.4\right)^2},u\left(-2,y,t\right)=0,u\left(2,y,t\right)=0,u\left(x,-2,t\right)=0,u\left(x,2,t\right)=0,0\le t\le6`,
          options: { color: BLUE },
        },
      ],
    },
    {
      label: 'チューリングパターン（反応拡散方程式の斑点）',
      flat: true,
      view: { dims: 3, half: 26, xy: [-26, 26, -26, 26] },
      items: [
        { latex: 'D=25', param: 'D', options: slider(2, 40, 1) },
        {
          latex: String.raw`u_t=\Delta u+0.1-u+u^2v,v_t=D\Delta v+0.9-u^2v,u\left(x,y,0\right)=1+0.1\sin\left(0.61x+1.7\cos0.23y\right)\cos\left(0.47y-\sin0.31x\right),v\left(x,y,0\right)=0.9,-25\le x\le25,-25\le y\le25,0\le t\le40`,
          options: { color: GREEN },
        },
      ],
    },
  ],
}
