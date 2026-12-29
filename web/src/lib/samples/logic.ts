// 欄「論理」（文書 23 の ST9）。ブール関数（最小項・ドントケア・⚙「ブール代数として読む」）と、命題論理・論理式で書いた領域。
// 最小項・論理式の行は描く物が無く、行の説明（最小項の番号・変数）と「詳しく」の真理値表・カルノー図・回路が見どころ。
// AB + ĀC のような回路の記法は、⚙「ブール代数として読む」を入れて開く（入れないと A・B・C のスライダーの積になる）。
import type { SampleGroup } from '../samples'
import { FV16A_LOGIC } from './fv16a.ts'
import { FV16C_LOGIC } from './fv16c.ts'
import { BLUE, GRAY, RED, knob } from './live.ts'

export const GROUP: SampleGroup = {
  field: '式と計算',
  title: '論理',
  samples: [
    {
      label: 'カルノー図による簡約（4 変数の最小項の和）',
      flat: true,
      view: { dims: 3, half: 5 },
      items: [{ latex: String.raw`\sum m(0,1,2,5,8,9,10)` }],
    },
    {
      label: 'コンセンサスの定理（AB + ĀC と冗長な項 BC）',
      flat: true,
      view: { dims: 3, half: 5 },
      items: [
        { latex: String.raw`AB+\overline A C`, options: { boolean: true } },
        { latex: String.raw`AB+\overline A C+BC`, options: { boolean: true } },
      ],
    },
    {
      label: '論理和 A + B の最小項',
      flat: true,
      view: { dims: 3, half: 5 },
      items: [{ latex: String.raw`\operatorname{minterms}\left(A+B\right)` }],
    },
    {
      label: '論理記号で書いた式の最小項（∧・∨・¬）',
      flat: true,
      view: { dims: 3, half: 5 },
      items: [{ latex: String.raw`\operatorname{minterms}(x_1 \land \neg x_2 \lor x_3)` }],
    },
    {
      label: 'ドントケアのある論理関数',
      flat: true,
      view: { dims: 3, half: 5 },
      items: [{ latex: String.raw`F\left(A,B\right)=\sum m\left(0\right)+\sum d\left(1,2\right)` }],
    },
    {
      label: '多数決関数と NAND の最小項',
      flat: true,
      view: { dims: 3, half: 5 },
      items: [
        { latex: String.raw`\operatorname{minterms}\left(AB+BC+CA\right)` },
        { latex: String.raw`\operatorname{minterms}\left(\overline{AB}\right)` },
      ],
    },
    {
      label: '論理式の最小項と変数の個数（AB + C と BC̄）',
      flat: true,
      view: { dims: 3, half: 5 },
      items: [
        { latex: String.raw`\operatorname{minterms}\left(AB+C\right)` },
        { latex: String.raw`\operatorname{minterms}\left(B\overline{C}\right)` },
      ],
    },
    {
      label: '全加算器の和と桁上がりの最小項',
      flat: true,
      view: { dims: 3, half: 5 },
      items: [
        { latex: String.raw`\operatorname{minterms}\left(A\oplus B\oplus C\right)` },
        { latex: String.raw`\operatorname{minterms}\left(AB+BC+CA\right)` },
      ],
    },
    {
      label: 'ブール方程式の解（A + B = 1, AB̄ = 0）',
      flat: true,
      view: { dims: 3, half: 5 },
      items: [{ latex: String.raw`A+B=1,\ A\overline{B}=0`, options: { boolean: true } }],
    },
    {
      label: '含意と逆の真理値（A ⇒ B と ¬A ∨ B）',
      flat: true,
      view: { dims: 3, half: 5 },
      items: [
        { latex: String.raw`\left(A\Rightarrow B\right)\iff\left(\neg A\lor B\right)` },
        { latex: String.raw`\left(A\Rightarrow B\right)\iff\left(B\Rightarrow A\right)` },
      ],
    },
    {
      label: '論理式で表す領域（分配法則による簡約）',
      flat: true,
      view: { dims: 3, half: 3 },
      items: [{ latex: String.raw`(x > 0 \land y > 0) \lor (x > 0 \land y \le 0)`, options: { color: '#2d70b3' } }],
    },
    // 集合の包含と等しさ（文書 26 の SN12）
    {
      label: '集合の相等と像（t² による区間の像）',
      flat: true,
      view: { dims: 3, half: 5, xy: [-3.2, 4.2, -0.6, 6.8] },
      items: [
        knob('a', 1.5, 0, 2.5, 0.1),
        { latex: String.raw`\left\{t^2\mid t\in\left[-1,a\right]\right\}=\left[0,4\right]` },
        { latex: String.raw`\left\{\left(t,t^2\right)\mid-1\le t\le a\right\}`, options: { color: BLUE, lineWidth: 4 } },
        { latex: String.raw`\left\{\left(-2,t^2\right)\mid-1\le t\le a\right\}`, options: { color: RED, lineWidth: 8 } },
        { latex: String.raw`\left\{\left(-2.5,s\right)\mid0\le s\le4\right\}`, options: { color: GRAY, lineWidth: 8 } },
      ],
    },
    {
      label: '集合の包含と反例（円板とひし形）',
      flat: true,
      view: { dims: 3, half: 2.5 },
      items: [
        knob('r', 1.2, 0.5, 2.3, 0.1),
        { latex: String.raw`\left\{\left(x,y\right)\mid x^2+y^2\le r^2\right\}\subseteq\left\{\left(x,y\right)\mid\left|x\right|+\left|y\right|\le2\right\}` },
        { latex: String.raw`\left|x\right|+\left|y\right|\le2`, options: { color: GRAY, opacity: 0.25 } },
        { latex: String.raw`x^2+y^2\le r^2`, options: { color: BLUE, opacity: 0.35 } },
      ],
    },
    ...FV16C_LOGIC,
    ...FV16A_LOGIC,
  ],
}
