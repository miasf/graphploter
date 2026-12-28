// 作用素を決める行の見分け（operatorText.ts）: 隠した行・まだ計算していない行も、名前の付いた定義としてほかの行へ渡る
import { latexToText } from './latex.ts'
import { operatorDefinition } from './operatorText.ts'

const raw = String.raw
let failures = 0
function check(latex: string, want: string | null) {
  const got = operatorDefinition(latexToText(latex).trim())
  if (got === want) return
  failures++
  console.log(`NG  ${latex} → ${JSON.stringify(got)}（${JSON.stringify(want)} のはず。${latexToText(latex)}）`)
}

// 番号の付いた作用素
check(raw`(T_af)(x)=f(x-a)`, 'T')
check(raw`\left(T_af\right)\left(x\right)=f\left(x-a\right)`, 'T')
check(raw`(S_cg)(t)=g(ct)`, 'S')
check(raw`(D_{\lambda}f)(x)=f(\lambda x)`, 'D')
check(raw`(\tau_af)(x)=f(x-a)`, 'tau')
check(raw`T_a(f)(x)=f(x-a)`, 'T')
check(raw`(A_{a,b}f)(x)=af(x)+b`, 'A')
// 決める行でないもの: 当てはめ・右辺が関数を使わない・数の番号・比べる文・ふつうの数列と関数
check(raw`y=(T_af)(x)`, null)
check(raw`(T_1(T_2f))(x)=(T_3f)(x)`, null)
check(raw`(T_1f)(3)=6`, null)
check(raw`(T_af)(x)=x-a`, null)
check(raw`T_n(x)=\cos(nx)`, null)
check(raw`a_nf(x)=f(x)`, null)
// 前からの形
check(raw`(Tf)(x)=f(x)+1`, 'T')
check('S(a)=(a_2,a_3,\\dots)', null)

if (failures > 0) throw new Error(`operatorText: ${failures} 件が違います`)
console.log('operatorText.test.ts: ok')
