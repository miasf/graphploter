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
      label: '4 変数の最小項の和 Σm(0–2, 5, 8–10)（「詳しく」のカルノー図で、四隅が 1 つの項にまとまる）',
      flat: true,
      view: { dims: 3, half: 5 },
      items: [{ latex: String.raw`\sum m(0,1,2,5,8,9,10)` }],
    },
    {
      label: '合意項 BC を足しても関数は同じ AB + ĀC（⚙ ブール代数として読む）',
      flat: true,
      view: { dims: 3, half: 5 },
      items: [
        { latex: String.raw`AB+\overline A C`, options: { boolean: true } },
        { latex: String.raw`AB+\overline A C+BC`, options: { boolean: true } },
      ],
    },
    {
      label: 'OR の最小項 minterms(A + B) = Σm(1, 2, 3)',
      flat: true,
      view: { dims: 3, half: 5 },
      items: [{ latex: String.raw`\operatorname{minterms}\left(A+B\right)` }],
    },
    {
      label: '最小項の番号を出す minterms(x₁ ∧ ¬x₂ ∨ x₃)（∧・∨・¬ の記号で書いた式）',
      flat: true,
      view: { dims: 3, half: 5 },
      items: [{ latex: String.raw`\operatorname{minterms}(x_1 \land \neg x_2 \lor x_3)` }],
    },
    {
      label: 'ドントケアのある関数 F(A, B) = Σm(0) + Σd(1, 2)（d の番号は 0 でも 1 でもよい）',
      flat: true,
      view: { dims: 3, half: 5 },
      items: [{ latex: String.raw`F\left(A,B\right)=\sum m\left(0\right)+\sum d\left(1,2\right)` }],
    },
    {
      label: '3 入力の多数決 AB + BC + CA と、NAND の上線 AB の最小項',
      flat: true,
      view: { dims: 3, half: 5 },
      items: [
        { latex: String.raw`\operatorname{minterms}\left(AB+BC+CA\right)` },
        { latex: String.raw`\operatorname{minterms}\left(\overline{AB}\right)` },
      ],
    },
    {
      label: 'AB + C と BC̄ の最小項（番号は式に出てくる変数だけで振る）',
      flat: true,
      view: { dims: 3, half: 5 },
      items: [
        { latex: String.raw`\operatorname{minterms}\left(AB+C\right)` },
        { latex: String.raw`\operatorname{minterms}\left(B\overline{C}\right)` },
      ],
    },
    {
      label: '全加算器の和 A ⊕ B ⊕ C と桁上がり AB + BC + CA の最小項',
      flat: true,
      view: { dims: 3, half: 5 },
      items: [
        { latex: String.raw`\operatorname{minterms}\left(A\oplus B\oplus C\right)` },
        { latex: String.raw`\operatorname{minterms}\left(AB+BC+CA\right)` },
      ],
    },
    {
      label: 'ブール方程式 A + B = 1, AB̄ = 0 を解く（⚙ ブール代数として読む）',
      flat: true,
      view: { dims: 3, half: 5 },
      items: [{ latex: String.raw`A+B=1,\ A\overline{B}=0`, options: { boolean: true } }],
    },
    {
      label: '含意 A ⇒ B は ¬A ∨ B と同値（恒真）、逆 B ⇒ A とは同値でない',
      flat: true,
      view: { dims: 3, half: 5 },
      items: [
        { latex: String.raw`\left(A\Rightarrow B\right)\iff\left(\neg A\lor B\right)` },
        { latex: String.raw`\left(A\Rightarrow B\right)\iff\left(B\Rightarrow A\right)` },
      ],
    },
    {
      label: '論理式で書いた領域 (x > 0 ∧ y > 0) ∨ (x > 0 ∧ y ≤ 0)（まとめると右半分 x > 0）',
      flat: true,
      view: { dims: 3, half: 3 },
      items: [{ latex: String.raw`(x > 0 \land y > 0) \lor (x > 0 \land y \le 0)`, options: { color: '#2d70b3' } }],
    },
    // 集合の包含と等しさ（文書 26 の SN12）
    {
      label: '影が [0, 4] とちょうど重なるのはいつ — y = t² の弧を t = a まで描いた影（赤）と [0, 4]（灰）。上の行の真偽は a = 2 だけ真（a を動かす）',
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
      label: '円板はいつまでひし形に収まるか — 半径 r が √2 を超えると、上の行の包含が偽になり、はみ出した点が出る（r を動かす）',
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
