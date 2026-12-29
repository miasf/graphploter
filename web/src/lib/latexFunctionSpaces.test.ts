// 関数を元とする空間の書き方: 丸括弧の span(1,x)・範囲を書かない \min_{a,b}・導関数の入った内積の行・括弧を省いた L^2[a,b]
import { latexToSetText, latexToText } from './latex.ts'

let failed = 0
const squeeze = (s: string) => s.replace(/\s+/g, '')
function check(latex: string, want: string | null) {
  for (const [name, convert] of [['保存した行', latexToText], ['打った行', latexToSetText]] as const) {
    let got: string | null
    try {
      got = squeeze(convert(latex))
    } catch {
      got = null
    }
    if (got !== (want === null ? null : squeeze(want))) {
      failed++
      console.error(`${name} ${latex}\n  期待: ${want}\n  実際: ${got}`)
    }
  }
}

// 関数の並び。数だけの span(1,2) は、ベクトル 1 本とも読めるので受けない
check(String.raw`V=\operatorname{span}(1,x)`, 'V=@span(1,x)')
check(String.raw`V=\operatorname{span}\left(1,\cos x,\sin x\right)`, 'V=@span(1,cos x,sin x)')
check(String.raw`\operatorname{span}((1,0),(0,1))`, '@span((1,0),(0,1))')
check(String.raw`V=\operatorname{span}\{1,x\}`, 'V=@span(1,x)')
check(String.raw`\operatorname{span}(1,2)`, null)

// どの文字も実数全体
check(String.raw`\min_{a,b}\lVert f-(a+bx)\rVert`, '@min(a∈ℝ)@min(b∈ℝ)@norm(f-(a+bx))')
check(String.raw`\inf_{a,b}\lVert f-(a+bx)\rVert`, '@inf(a∈ℝ)@inf(b∈ℝ)@norm(f-(a+bx))')
check(String.raw`\min_{a,b\in\mathbb{R}}\lVert f-(a+bx)\rVert`, '@min(a∈ℝ)@min(b∈ℝ)@norm(f-(a+bx))')
// 今までの下付き
check(String.raw`\min_{t\in[0,1]}t^2`, '@min(t,0,1)t^(2)')
check(String.raw`\inf_{R}(S)`, '@infof(S,R)')

// 内積の行の導関数
check(String.raw`\langle f,g\rangle=\int_0^1f'(x)g'(x)\,dx`, "@dot(f,g)=@int(x,0,1)(f'(x)g'(x))")
check(String.raw`\langle f,g\rangle=\int_0^1f'g'\,dx`, "@dot(f,g)=@int(x,0,1)(f'(x)g'(x))")
check(String.raw`\langle f,g\rangle=\int_0^1fg\,dx`, '@dot(f,g)=@int(x,0,1)(f(x)g(x))')

// 範囲を落とさない
check(String.raw`\lVert f\rVert_{L^2[0,1]}`, '@lpnormon(f,2,[0,1])')
check(String.raw`\lVert f\rVert_{L^2([0,1])}`, '@lpnormon(f,2,[0,1])')
check(String.raw`\lVert f\rVert_{L^2}`, '@lpnorm(f,2)')

if (failed) throw Error(`${failed} 件の失敗`)
console.log('関数の空間の書き方: 全部通過')
