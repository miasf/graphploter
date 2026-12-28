// 道の反復積分の書き方（iteratedText.ts）。node --experimental-strip-types で流す
import { latexToText } from './latex.ts'

let failures = 0
function check(name: string, got: unknown, want: unknown = true) {
  if (JSON.stringify(got) === JSON.stringify(want)) return
  failures++
  console.log(`NG  ${name}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
}

const R = String.raw
const text = (s: string) => latexToText(s).replace(/\s+/g, '')
const reads = (latex: string, want: string) => check(latex, text(latex), want)

// 条件で書いた順
reads(R`\int_{s<t}dX^1_s\,dX^2_t`, '(@iterint(X,1,X,2))')
reads(R`\int_{t>s}dX^1_s\,dX^2_t`, '(@iterint(X,1,X,2))')
reads(R`\int_{s<t}dX^2_t\,dX^1_s`, '(@iterint(X,1,X,2))')
reads(R`\int_{t<s}dX^1_s\,dX^2_t`, '(@iterint(X,2,X,1))')
reads(R`\iint_{0\le s\le t\le1}\mathrm{d}X_s^{1}\,\mathrm{d}X_t^{2}`, '(@iterintin(0,1,X,1,X,2))')
reads(R`\int_{0<t_1<t_2<t_3<1}dX^1_{t_1}dX^2_{t_2}dX^1_{t_3}`, '(@iterintin(0,1,X,1,X,2,X,1))')
reads(R`\int_{s<t}dP_1\left(s\right)\,dP_2\left(t\right)`, '(@iterint(P,1,P,2))')
reads(R`\int_{s<t}dx_s\,dy_t`, '(@iterint(x,0,y,0))')
reads(R`\int_{s<t}d\gamma^{(1)}_sd\gamma^{(2)}_t`, '(@iterint({gamma},1,{gamma},2))')
// 入れ子で書いたもの
reads(R`\int_0^1\int_0^tdX^1_s\,dX^2_t`, '(@iterintin(0,1,X,1,X,2))')
reads(R`\int_0^1\left(\int_0^tdX^1_s\right)dX^2_t`, '(@iterintin(0,1,X,1,X,2))')
reads(R`\int dX^1`, '(@iterint(X,1))')
reads(R`\int_0^1dX^2_t`, '(@iterintin(0,1,X,2))')
// 式の中
reads(R`\frac{1}{2}\left(\int_{s<t}dX^1_s\,dX^2_t-\int_{s<t}dX^2_s\,dX^1_t\right)`, '((1)/(2))((@iterint(X,1,X,2))-(@iterint(X,2,X,1)))')
// 名前を付けた行。肩の番号が成分と違えば、べきのまま
reads(R`S^{12}=\int_{s<t}dX^1_s\,dX^2_t`, 'S_12=(@iterint(X,1,X,2))')
reads(R`S^1=\int dX^1`, 'S_1=(@iterint(X,1))')
reads(R`S^2=\int dX^1`, 'S^(2)=(@iterint(X,1))')
// 触らないもの: ふつうの積分・確率積分・微分形式・時刻の合わないもの
reads(R`\int_0^1\int_0^t2s\,ds\,dt`, '@int(t,0,1)(@int(s,0,t)(2s))')
reads(R`\int_0^1x\,dx`, '@int(x,0,1)(x)')
check('∫W dW', text(R`\int_0^1W_t\,dW_t`).includes('iterint'), false)
check('∫dW', text(R`\int_0^1dW_t`).includes('iterint'), false)
for (const s of [R`\int_{s<t}dX^1_s\,dX^2_u`, R`\int_{s<t<u}dX^1_s\,dX^2_t`, R`\int_0^1\int_0^sdX^1_s\,dX^2_t`]) {
  let out = ''
  try {
    out = text(s)
  } catch {
    // 今までの誤りのまま
  }
  check(s, out.includes('iterint'), false)
}
if (failures > 0) throw new Error(`${failures} 件失敗`)
console.log('iteratedText: ok')
