import { asEquality, isPlainNumberRow, leftName } from './repeatedValue.ts'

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
check('かっこの中のコンマ', asEquality('I=max(1,2)'), 'max(1,2)=I')
check('条件の付いた行はそのまま', asEquality('I=1/6, x>0'), 'I=1/6, x>0')
check('= が 2 つの行はそのまま', asEquality('I=1/6=J'), 'I=1/6=J')

const known = new Map([['I', false]])
check('上の行が決めた名前', leftName('I=1/6', known), 'I')
check('決めていない名前', leftName('J=1/6', known), undefined)
check('式の左辺', leftName('2I=1/3', known), undefined)
check('大小の行', leftName('I<=1', known), undefined)

if (failed > 0) throw new Error(`${failed} 件失敗`)
console.log('repeatedValue: 全部通った')
