// 多項式の項と根のボタンを出す行（views/polynomialRow.ts）のテスト。実行: npm test -- polynomialRow
import { hasFeature } from './views/features.ts'
import { isComplexPolynomial, isLogImage, isRootFamily, polynomialOf, polynomialOn, polynomialToggled } from './views/polynomialRow.ts'
import { patchView } from './views/settings.ts'
import type { PlotItem } from './types.ts'

function check(name: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) !== JSON.stringify(want)) throw Error(`${name}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
}
const row = (latex: string, more: Partial<PlotItem> = {}) => ({ latex, ...more }) as PlotItem
const R = String.raw

// 1. 複素数 1 つの多項式の定義
for (const l of [
  R`f\left(z\right)=z^3-2z+2`, R`f(z)=1+z+z^2+z^3+z^4`, R`p(w)=w^{5}-1`, R`f(z)=\left(z-1\right)^2+3i`, R`g_1(z)=\frac{z^2}{2}-iz`, R`f(z)=\alpha z^2+\beta z+1`,
  R`f(z)=\sum_{k=0}^{4}z^k`, R`P(\zeta)=\zeta^2+\zeta+1`,
]) check(l, isComplexPolynomial(l), true)
for (const l of [R`f(x)=x^2+1`, R`f(z)=e^z+1`, R`f(z)=e^{iz}+z`, R`f(z)=\frac{1}{z}+z`, R`f(z)=\sin z+z`, R`f(z)=z^2`, R`f(z)=3+i`, R`z=x^2+1`, R`f(z,w)=z+w`, R`f(z)=\overline{z}+z`, R`f(z)=\left|z\right|+z`]) check(l, isComplexPolynomial(l), false)

// 2. 係数に x・y のある z の方程式
for (const l of [R`xz^2+yz+1=0`, R`z^3+xz+y=0`, R`z^{2}+\left(x+iy\right)z+1=0`, R`z^2=xz+y`, R`xz^2+yz+1=0,z\in\mathbb{C}`, R`\left(z-x\right)^2=y`, R`z^4+xz^2+yz=1`]) check(l, isRootFamily(l), true)
for (const l of [R`x^2+y^2+z^2=1`, R`z=x^2+y^2`, R`xy+yz+zx=1`, R`z^3-3z+c=0`, R`z^2+wz+x=0`, R`x^2+y^2=1`, R`xz^2+yz+1>0`, R`\sin z+xz^2=y`, R`z^x+z=y`, R`z^2=x`]) check(l, isRootFamily(l), false)

// 3. 対数の像
for (const l of [R`\left(\ln\left|z\right|,\ln\left|w\right|\right)`, R`\operatorname{amoeba}\left(f\right)`, R`\left(\frac{\ln\left|z\right|}{\ln t},\frac{\ln\left|w\right|}{\ln t}\right)`, R`\left(\log_{t}\left|z\right|,\log_{t}\left|w\right|\right)`, R`\left\{\left(\ln\left|z\right|,\ln\left|w\right|\right)\mid\left(z,w\right)\in\mathbb{C}^{2},z+w=1\right\}`, R`A=\operatorname{amoeba}(f)`]) check(l, isLogImage(l), true)
for (const l of [R`\left(\arg z,\arg w\right)`, R`\operatorname{coamoeba}(f)`, R`\left(\ln\left|z\right|,\ln\left|w\right|\right)=\left(0,0\right)`, R`\left(1,2\right)`, R`\operatorname{dominant}(f)`, R`\ln\left|z\right|`]) check(l, isLogImage(l), false)

// 4. 行ごとに 1 つ。スライダーの行には出さず、入れた行は誤りでも戻せる
const F = R`f(z)=z^3-2z+2`
check('スライダー', polynomialOf({ latex: 'a=2', param: 'a' } as unknown as PlotItem), null)
check('入れた行', polynomialOf(row('?', { view: { fold: true }, error: '…' })), 'root_shadow')
check('⚙', [hasFeature(row(F), 'term_arrows'), hasFeature(row(F), 'root_shadow'), hasFeature(row('y=x'), 'term_arrows')], [true, false, false])

// 5. 押すと入り、もう一度で元の設定に戻る（調べる点は残る）
const on = patchView({ termx: 2 }, polynomialToggled(row(F), 'term_arrows'))
check('入れる', on, { termx: 2, terms: true })
check('入っているか', polynomialOn(row(F, { view: on }), 'term_arrows'), true)
check('戻す', patchView(on, polynomialToggled(row(F, { view: on }), 'term_arrows')), { termx: 2 })
console.log('polynomialRow: 全部通過')
