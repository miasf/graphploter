// staleWork.ts のテスト（書き換えた式の、前の計算を捨てる決まり）。実行: npm test
import { AskedText, heads } from './staleWork.ts'

function check(actual: unknown, expected: unknown, name: string) {
  if (JSON.stringify(actual) !== JSON.stringify(expected)) throw new Error(`${name}: ${JSON.stringify(actual)} → expected ${JSON.stringify(expected)}`)
}

{
  const pending = new Map([
    [3, { worker: 1 }],
    [4, { worker: 0 }],
    [5, { worker: 1 }],
    [9, { worker: 0 }],
  ])
  check(heads(pending).map((h) => h[0]), [3, 4], '担当ごとに、いちばん先に頼んだものだけが計算中')
  pending.delete(3)
  check(heads(pending).map((h) => h[0]), [4, 5], '返事が届いたら、次の頼み')
  check(heads(new Map()), [], '何も頼んでいない')
}
{
  const t = new AskedText()
  check(t.outdated(1, 'x', () => ''), false, '頼んだことの無い行')
  t.note(1, 'y=x^2', 'f(x)=x')
  check(t.outdated(1, 'y=x^2', () => 'f(x)=x'), false, '同じ文（スライダーの値だけの変化は文に出ない）')
  check(t.outdated(1, 'y=x^{20}', () => 'f(x)=x'), true, '自分の式が変わった')
  check(t.outdated(1, 'y=x^2', () => 'f(x)=x+1'), true, '渡したほかの行が変わった')
  t.note(1, 'y=x^{20}', 'f(x)=x')
  check(t.outdated(1, 'y=x^{20}', () => 'f(x)=x'), false, '頼み直した後')
  t.forget(1)
  check(t.outdated(1, 'z', () => ''), false, '消した行')
}
console.log('staleWork: ok')
