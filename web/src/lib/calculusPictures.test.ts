// 測度・劣微分・時間尺度の図（文書 41 の CG7）の、画面の側: 新しく打った行の印と、つかんだ点が書き換える数。計算は core/tests/calculus_pictures.rs。
// 実行: npm test -- calculusPictures
import { columnMark, withLineMark } from './views/lineMark.ts'
import { rewriteNumber } from './views/rewrite.ts'
import { slideValue } from './views/sphere.ts'
import { hasFeature } from './views/features.ts'
import { supportSlope } from './views/supportRow.ts'

let failures = 0
function check(name: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) !== JSON.stringify(want)) {
    failures++
    console.log(`NG  ${name}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
  }
}
const raw = String.raw

for (const [latex, want] of [
  [raw`\int_{\left[0,2\right]}x^2\,d\mu`, 'bars'],
  [raw`\int_{\left[0,3\right]}f\,d\left(2\delta_{c}\right)`, 'bars'],
  [raw`\int_{\left[0,3\right]}x\,dF\left(x\right)`, 'bars'],
  [raw`\int_{\left(0,4\right]}x\,dG`, 'bars'],
  [raw`\int_0^3x\,dF\left(x\right)`, 'plane'],
  [raw`\int_0^3f\,dG`, 'plane'],
  // ふつうの積分・等式・積分を含むほかの式には付けない
  [raw`\int_0^3x\,dx`, null],
  [raw`\int_{\left[0,1\right]}x\,dx`, null],
  [raw`\int_{\left[0,2\right]}x\,d\mu=3`, null],
  [raw`y=\int_0^xt\,dF\left(t\right)`, null],
  [raw`2\int_0^3x\,dF\left(x\right)`, null],
  [raw`\int_{\mathbb{T}}t\,\Delta t`, null],
] as const) check(latex, columnMark(latex), want)

const measured = raw`\int_{\left[0,2\right]}x^2\,d\mu`
check('打った行', withLineMark(undefined, '', measured), { bars: 'column' })
check('不定積分の等式', [raw`\int 2x\,dx=x^2`, raw`\int_0^12x\,dx=1`, raw`y=\int 2x\,dx`].map((s) => withLineMark(undefined, '', s)?.line === true), [true, false, false])
check('保存した不定積分の行', withLineMark(undefined, raw`\int 2x\,dx=x^3`, raw`\int 2x\, dx=x^3`), undefined)
check('積分の書き方が変わる', withLineMark({ bars: 'column' }, measured, raw`\int_0^2x\,dF\left(x\right)`), { plane: 'column' })
check('積分でなくなれば外す', withLineMark({ bars: 'column' }, measured, 'y=x'), undefined)
check('保存した行の中身を直しても、前の絵のまま', withLineMark(undefined, measured, raw`\int_{\left[0,3\right]}x^2\,d\mu`), undefined)
check('⚙ で選んだ軸は変えない', withLineMark({ plane: 'x' }, '', raw`\int_0^3x\,dF\left(x\right)`), { plane: 'x' })

// 定義の行の数（計算エンジンの `number:名前:番目`）を書き換える
check('段の高さ', rewriteNumber(raw`F\left(x\right)=x+2\left\lfloor x\right\rfloor`, 0, 2.5), raw`F\left(x\right)=x+2.5\left\lfloor x\right\rfloor`)
check('重み', rewriteNumber(raw`\mu=\lambda+2\delta_1`, 0, 3), raw`\mu=\lambda+3\delta_1`)
check('時間尺度の点', rewriteNumber(raw`\mathbb{T}=\left\{0,1,3\right\}`, 1, 1.5), raw`\mathbb{T}=\left\{0,1.5,3\right\}`)
check('分数の点', rewriteNumber(raw`\mathbb{T}=\left\{0,\frac14,1\right\}`, 1, 1.2), raw`\mathbb{T}=\left\{0,\frac{1.2}4,1\right\}`)
// 上へ 1 動かすと、高さ f(a) = 2 の柱の重みは 1/2 増える
check('傾き', slideValue({ slide: 'param:h', value: 1, slope: [0, 0.5, 0], range: [0.02, 1000], around: false }, [2, 2, 0], [2.3, 3, 0]), 1.5)

// 劣微分の ⚙: 図に付いてきた傾き・⚙ の値・2 変数（項目を出す行）
const up = (slide: string, value: number) => ({ slide, value, slope: [0, 1, 0] as [number, number, number], range: [-9, 9] as [number, number], around: false })
check('1 変数の傾き', supportSlope(undefined, { handles: [{ at: [2, 1, 0], write: [null, up('slope', 0.5), null] }] }), { slope: [0.5, 0], plane: false })
check('平面の傾き', supportSlope({ slope2: 0.25 }, { handles: [{ at: [2, 0, 1], write: [null, null, up('slope', 0.5)] }, { at: [0, 2, 1], write: [null, null, up('slope2', 0.75)] }] }), { slope: [0.5, 0.25], plane: true })
check('2D の傾きの点', supportSlope(undefined, { handles: [{ at: [0.5, -1, 0], write: [{ setting: 'slope' }, { setting: 'slope2' }, null] }] }), { slope: [0.5, -1], plane: true })
const row = (latex: string, kind: string) => hasFeature({ latex, kind, scene: null, error: null } as unknown as Parameters<typeof hasFeature>[0], 'support')
check('⚙ を出す行', [row(raw`\partial f\left(0\right)`, '数直線の集合 [−1, 1]（∂f(0) = [−1, 1]（劣微分））'), row(raw`\partial f\left(0,0\right)`, '支える平面の傾きの集合（∂f(0, 0) = …（劣微分。支える平面の傾き））')], [true, true])
check('⚙ を出さない行', [row(raw`\partial A`, '集合'), row(raw`\partial_{C}f\left(0\right)`, '…（クラークの劣微分）'), row(raw`s\in\partial f\left(0\right)`, '成り立つ（真）（∂f(0) = [−1, 1]（劣微分））'), row(raw`\partial f\left(0\right)=\left[-1,1\right]`, '成り立つ（真）（∂f(0) = [−1, 1]（劣微分））')], [false, false, false, false])

if (failures > 0) throw new Error(`${failures} 件が合わない`)
console.log('calculusPictures: OK')
