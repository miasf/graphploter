import { asEquality, headName, isPlainNumberRow, leftName, restatedDefinition } from './repeatedValue.ts'

let failed = 0
function check(name: string, got: unknown, want: unknown) {
  if (got === want) return
  failed++
  console.error(`NG  ${name}\n    結果: ${String(got)}\n    期待: ${String(want)}`)
}

check('数だけ', isPlainNumberRow('a=3'), true)
check('負の小数', isPlainNumberRow('a = -0.5'), true)
check('分数は数だけの行でない', isPlainNumberRow('I=\\frac16'), false)
check('積分', isPlainNumberRow('I=\\int_0^1xdx'), false)
check('左右を入れかえる', asEquality('I=1/6'), '1/6=I')
check('集合の印の括弧', asEquality('U=(⦃1,5⦄)'), '⦃1,5⦄=U')
check('かっこの中のコンマ', asEquality('I=max(1,2)'), 'max(1,2)=I')
check('条件の付いた行はそのまま', asEquality('I=1/6, x>0'), 'I=1/6, x>0')
check('= が 2 つの行はそのまま', asEquality('I=1/6=J'), 'I=1/6=J')

const known = new Map([['I', false]])
check('上の行が決めた名前', leftName('I=1/6', known), 'I')
check('ギリシャ文字の名前', leftName('{Gamma} =i', new Map([['Gamma', false]])), 'Gamma')
check('番号つきの名前', leftName('b_2=i', new Map([['b2', false]])), 'b2')
check('決めていない名前', leftName('J=1/6', known), undefined)
check('式の左辺', leftName('2I=1/3', known), undefined)
check('大小の行', leftName('I<=1', known), undefined)

// 集合・行列の名前の 2 行目（答えの真偽は計算エンジンが出す）
check('並べた集合', restatedDefinition('U=(⦃1,5⦄)', 'U', true), '⦃1,5⦄=U')
check('保存した行の並べた集合', restatedDefinition('U=⦃1,5⦄', 'U', false), '⦃1,5⦄=U')
check('空集合', restatedDefinition('U=∅', 'U', true), '∅=U')
check('行列', restatedDefinition('A= ⟦1,2;3,4⟧', 'A', false), '⟦1,2;3,4⟧=A')
check('新しい行の条件の集合', restatedDefinition('A= ⦃x∣x>0⦄', 'A', true), '⦃x∣x>0⦄=A')
check('直交補空間', restatedDefinition('B=A^(⟂)', 'B', false), 'A^(⟂)=B')
check('保存した条件の集合は図のまま', restatedDefinition('A= ⦃x∣x>0⦄', 'A', false), null)
check('自分を使う右辺', restatedDefinition('A=A∪⦃1⦄', 'A', true), null)
check('ほかの名前', restatedDefinition('A=B∪⦃1⦄', 'A', true), 'B∪⦃1⦄=A')
check('関数は変えない', restatedDefinition('f(x)=x+1', 'f', true), null)
check('数は repeatedParams の受け持ち', restatedDefinition('I=1/6', 'I', true), null)
check('違う名前', restatedDefinition('V=⦃1⦄', 'U', true), null)
check('条件の付いた行', restatedDefinition('A=⦃1⦄, x>0', 'A', true), null)
check('途中の行の名前', headName('U=\\{1,'), 'U')
check('y= は名前でない', headName('y='), null)

if (failed > 0) throw new Error(`${failed} 件失敗`)
console.log('repeatedValue: 全部通った')
