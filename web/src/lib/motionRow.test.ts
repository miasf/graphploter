// 複素の時間と経路の図のボタンを出す行（views/motionRow.ts）のテスト。実行: npm test -- motionRow
import { hasFeature } from './views/features.ts'
import { complexRowsFor } from './views/complexRows.ts'
import { nonCoordUses } from './coords.ts'
import { definedPaths } from './views/quotientRows.ts'
import { MOTION_NAMES, motionNoteGhost, motionOf, motionOn, motionToggled } from './views/motionRow.ts'
import { patchView } from './views/settings.ts'
import { latexToSetText, latexToText } from './latex.ts'
import type { PlotItem } from './types.ts'

function check(name: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) !== JSON.stringify(want)) throw Error(`${name}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
}
const row = (latex: string, more: Partial<PlotItem> = {}) => ({ latex, ...more }) as PlotItem
const kind = (latex: string, more: Partial<PlotItem> = {}) => motionOf(row(latex, more))
const R = String.raw

// 1. 複素の時間の微分方程式
for (const l of [
  R`\frac{dw}{dt}=w^2,\ w(0)=1`, R`w'=1+w^2,\ w(0)=0`, R`w''\left(t\right)=-w\left(t\right),\ w\left(0\right)=1,\ w'\left(0\right)=0`, R`W'(s)=C'(s)W(s)^2,\ W(0)=1`,
  R`y'(t)=y(t),\ y(0)=1,\ t\in\mathbb{C}`, R`z'(t)=iz(t),\ z(0)=1`, R`\frac{d^2w}{dt^2}=-w`,
]) check(l, kind(l), 'time')
for (const l of [R`y'=y^2,\ y(0)=1`, R`\frac{dy}{dt}=y`, R`\frac{\partial w}{\partial t}=w`, R`w=z^2`, R`f'(x)=2x`, R`\left\{z\in\mathbb{C}\mid f'\left(z\right)=0\right\}`, R`\forall t\ w'(t)=w(t)`, R`x'=y,\ y'=-x,\ z'=1`, R`z=x^2`]) check(l, kind(l), null)

// 2. 経路の上の積分
for (const l of [R`\int_{\gamma_s}\frac{dz}{z}`, R`\int_\gamma\bar{z}\,dz`, R`\int_{C}z^2\,dz`, R`\int_{\left(1-s\right)\gamma_0+s\gamma_1}\frac{dz}{z}`, R`\oint_{\Gamma}e^z\,dz`]) check(l, kind(l), 'path')
for (const l of [R`\int_0^1x\,dx`, R`\oint_{\left|z\right|=1}\frac{dz}{z}`, R`\int_{\gamma_0}\frac{dz}{z}=\pi i`, R`\int_Cx\,ds`, R`\int_{\gamma_0}\frac{dz}{z}-\int_{\gamma_1}\frac{dz}{z}`]) check(l, kind(l), null)

// 3. 随伴族の曲面と、複素ベクトルの回転
for (const l of [R`S\left(u,v\right)=\operatorname{Re}\left(e^{-i\theta}\Phi\left(u+iv\right)\right)`, R`S(\zeta)=\operatorname{Re}(e^{-i\theta}\Phi(\zeta))`, R`\operatorname{Re}\left(e^{i\theta}\left(\cosh\left(u+iv\right),\sinh\left(u+iv\right),1\right)\right)`]) check(l, kind(l), 'family')
for (const l of [R`\operatorname{Re}\left(e^{i\theta}\mathbf{v}\right)`, R`P=\operatorname{Re}(e^{i\theta}\mathbf v)`, R`P(t)=\operatorname{Re}(e^{it}(1,i,0)),\ 0\le t\le2\pi`, R`\left(\operatorname{Re}\left(e^{it}\right),\operatorname{Re}\left(ie^{it}\right),0\right)`]) check(l, kind(l), 'turn')
for (const l of [R`\operatorname{Re}\left(z^2\right)`, R`\lVert\operatorname{Re}(e^{i\theta}\mathbf v)\rVert=1`, R`\operatorname{Re}\mathbf{v}`, R`y=\operatorname{Re}(x)`, R`e^{i\theta}`]) check(l, kind(l), null)

// 4. スライダー・補助の行には出さない。⚙ は、その行だけに
check('スライダー', kind('w=2', { param: 'w' } as unknown as Partial<PlotItem>), null)
check('補助の行', kind(R`\int_\gamma\frac{dz}{z}`, { integralOf: 3 } as Partial<PlotItem>), null)
check('⚙', [hasFeature(row(R`w'=w^2,\ w(0)=1`), 'motion'), hasFeature(row('y=x'), 'motion')], [true, false])

// 5. 押すと入り、もう一度で元の設定に戻る（つまんだ点は残る）。t ∈ ℂ の行は、初めから入っていて、押すと外れる
const w = R`w'=w^2,\ w(0)=1`
const on = patchView({ timex: 2 }, motionToggled(row(w)))
check('入れる', on, { timex: 2, motion: true })
check('戻す', patchView(on, motionToggled(row(w, { view: on }))), { timex: 2 })
const c = R`w'=w^2,\ w(0)=1,\ t\in\mathbb{C}`
check('初めから', [motionOn(row(w)), motionOn(row(c))], [false, true])
check('虚数の係数', [R`z'(t)=iz(t),\ z(0)=1`, R`\frac{du}{dt}=-2iu`, R`u'=\left(1+i\right)u,\ u(0)=1`, R`w'=w,\ w(0)=i`, R`U'(t)=-iHU(t)`, R`y'=\sin(x)y`, R`x_i'=x_i`, R`f'(z)=2iz`].map((l) => motionOn(row(l))), [true, true, true, false, false, false, false, false])
const off = patchView(undefined, motionToggled(row(c)))
check('外す', [off, motionOn(row(c, { view: off }))], [{ motion: false }, false])
check('外してから入れる', patchView(off, motionToggled(row(c, { view: off }))) ?? {}, {})
check('名前の長さ', Object.values(MOTION_NAMES).every((n) => n.on.length <= 10), true)

// 6. 時間の経路の行 C: t = γ(s) は、s の経路の定義
for (const text of [latexToText, latexToSetText]) {
  const one = (l: string) => text(l).replace(/\s+/g, '')
  check('経路', one(R`C\colon t=1-e^{-is},\ 0\le s\le\pi`), 'C(s)=@cases(1-e^(-is),0<=s<=pi)')
  check('経路（:）', one(R`C_1:t=2s,\ 0\le s\le1`), 'C_1(s)=@cases(2s,0<=s<=1)')
  check('経路（t(s)）', one(R`C\colon t(s)=is,\ 0\le s\le1`), 'C(s)=@cases(is,0<=s<=1)')
check('経路（τ と θ）', one(R`C\colon\tau=e^{i\theta},\ 0\le\theta\le\pi`), 'C(theta)=@cases(e^(itheta),0<=theta<=pi)')
  // 今までの道と図形は、そのまま
  check('z の経路', one(R`C\colon z=(1+i)t,\ 0\le t\le1`), 'C=⦃(x,y,z)∣z=(1+i)t,0<=t<=1⦄')
  check('円', one(R`C\colon x^2+y^2=1`), 'C=⦃(x,y)∣x^(2)+y^(2)=1⦄')
}

// 7. 複素の時間の値を聞く行には、方程式の行と条件の行を渡す（実数の時間の値は、今までどおり odeConditions.ts）
const w0 = "w'=w^(2), w(0)=1"
const given = (rows: string[], at = rows.length - 1) => complexRowsFor(rows, at)
check('w(i)', given([w0, 'w(i)']), [0])
check('経路の途中', given([w0, 'C(s)=@cases(e^(is),0<=s<=1)', 'w(C(1))=-1']), [0])
check('沿って', given([w0, 'w の C に沿った解析接続']), [0])
check('条件が別の行', given(["w'=w^(2)", 'w(0)=1', "w'(1+i)"]), [0, 1])
check('実数の時間', given([w0, 'w(2)']), [])
check('関数の値', given([w0, 'w(sin(2))']), [])
check('別の名前', given([w0, 'u(i)']), [])

// 8. 注の高さ: 動かしても、写しの長さは変わらない
const a = 's = 0.3: 積分は πi、長さは 約 2.3、いちばん近い特異点 z = 0 まで 約 0.4'
const b = 's = 0.5: 積分は 値なし（経路が特異点を通るか、値が決まりません）、長さは 約 2、いちばん近い特異点 z = 0 まで 約 0'
check('経路の注', motionNoteGhost(a), motionNoteGhost(b))
check('写しは、元より短くない', motionNoteGhost(b).length >= b.length, true)
check('経路の注', motionNoteGhost('C1: t = 2 で w = −1、C2: t = 2 で w = −1。終わりの値は同じ'), motionNoteGhost('C1: t = 2 で w = −1、C2: 途中で特異点 t = 1 に当たるので、その先の値はありません'))

// 9. 経路の行で決めた名前は、積分の下に範囲の欄を出さない
const paths = (l: string) => [...definedPaths([latexToSetText(l)])]
check('γ_s', paths(R`\gamma_s(t)=(1-s)e^{it}+se^{-it},\ 0\le t\le\pi`).includes(R`\gamma_s`), true)
check('γ_0', paths(R`\gamma_0(t)=e^{it},\ 0\le t\le\pi`).includes(R`\gamma_0`), true)
check('C_s', paths(R`C_s(t)=(1-s)e^{it}+se^{-it},\ 0\le t\le\pi`), ['C_s'])
check('時間の経路', paths(R`C_1\colon t=2s,\ 0\le s\le1`), ['C_1'])

// 10. 定義の右辺で回す角に使った θ は、座標でなくスライダー（θ = 0.5 の行を円柱座標の面にしない）
const other = (l: string) => [...nonCoordUses(latexToSetText(l))]
check('面の定義', other(R`S(u,v)=\operatorname{Re}(e^{-i\theta}\Phi(u+iv))`), ['theta'])
check('ζ の面', other(R`S(\zeta)=\operatorname{Re}(e^{-i\theta}\Phi(\zeta))`), ['theta'])
check('成分の組', other(R`S(u,v)=(u\cos\theta,v,0)`), ['theta'])
check('引数の θ', other(R`f(\theta)=e^{i\theta}`), [])
check('極座標の曲線', other(R`r=1+\cos\theta`), [])
check('実数の関数', other(R`g(a)=\cos\theta`), [])
