// 行に分けて書いた媒介変数の曲線・曲面を合わせる（jointRows.ts）。実行: npm test
import { resolveJoints, type DeclaredLetter, type JointSource } from './jointRows.ts'
import { resolveSpans } from './spanRows.ts'

let failures = 0
function check(name: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) !== JSON.stringify(want)) {
    failures++
    console.log(`NG  ${name}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
  }
}
const raw = String.raw

type Tuple = [letters: string[], bases: string[]]
const C2: Tuple = [['z', 'w'], ['ℂ', 'ℂ']]

/** `#` で始まる行はメモ、`$a` はスライダー、`!` で始まる行は案内のボタンを押した行。`tuple` は、一覧の宣言の組 */
function run(rows: string[], tuple?: Tuple) {
  const sliders = rows.filter((r) => r.startsWith('$')).map((r) => r.slice(1))
  const list: JointSource[] = rows.map((t, id) => (t.startsWith('#') ? { id, latex: null, note: t.slice(1) } : t.startsWith('$') ? { id, latex: null } : { id, latex: t.replace(/^!/, ''), joined: t.startsWith('!') }))
  const declared = (_id: number, name: string): DeclaredLetter | null =>
    tuple && tuple[0].some((n) => n.replace(/[{}_]/g, '') === name) ? { row: 99, letters: tuple[0].map((n, k) => ({ name: n, base: tuple[1][k] })), tuple: true } : null
  return { list, sliders, out: resolveJoints(list, (n) => sliders.includes(n), () => false, declared) }
}
/** 描く行と、その文 */
const drawn = (rows: string[], tuple?: Tuple) => [...run(rows, tuple).out.joints.values()].map((j) => [j.owner, j.source.replace(/\s/g, '')])
const members = (rows: string[], tuple?: Tuple) => [...run(rows, tuple).out.members.keys()]
const hints = (rows: string[], tuple?: Tuple) => [...run(rows, tuple).out.hints.values()]
/** 今までの読みのまま（図・説明・ボタンのどれも無い） */
const untouched = (rows: string[], tuple?: Tuple) => {
  const { joints, members, hints, offers } = run(rows, tuple).out
  check(`変わらない: ${rows.join(' ; ')}`, [joints.size, members.size, hints.size, offers.size], [0, 0, 0, 0])
}

const Z = 'z=2e^{it}'
const W = 'w=z^2'

// ---- 合わせる ----
check('宣言した組', drawn([Z, W], C2), [[1, '@joint(z,2,2e^(it);w,2,z^(2))']])
check('合わせられた行', members([Z, W], C2), [0])
check('宣言が無くても', drawn([raw`z=t+\frac i3`, raw`w=\frac1z`]).map((d) => d[0]), [1])
check('行の並びが逆', drawn([W, Z], C2), [[0, '@joint(z,2,2e^(it);w,2,z^(2))']])
check('左右が逆', drawn(['2e^{it}=z', 'z^2=w'], C2), [[1, '@joint(z,2,2e^(it);w,2,z^(2))']])
check('向きが逆（z を w で）', drawn(['w=e^{it}', 'z=w^3'], C2), [[1, '@joint(z,2,w^(3);w,2,e^(it))']])
check('宣言の並び', drawn([Z, W], [['w', 'z'], ['ℂ', 'ℂ']]), [[1, '@joint(w,2,z^(2);z,2,2e^(it))']])
check('どちらも t の式（宣言あり）', drawn(['z=e^{it}', 'w=e^{2it}'], C2).map((d) => d[0]), [1])
check('実数の z = t', drawn(['z=t', raw`w=\frac1z`]).length, 1)
check('ほかの名前の媒介変数は t に', drawn(['z=2e^{iu}', W], C2), [[1, '@joint(z,2,2e^(it);w,2,z^(2))']])
check('範囲の行のある名前', drawn(['z=e^{is}', W, raw`0\le s\le\pi`], C2), [[1, '@joint(z,2,e^(it);w,2,z^(2))']])
check('曲面', drawn([raw`z=re^{i\theta}`, 'w=z^3', raw`0\le r\le1`, raw`0\le\theta\le2\pi`]), [[1, '@joint(z,2,ue^(iv);w,2,z^(3))']])
check('番号の付いた文字', drawn(['z_1=e^{it}', 'z_2=z_1^2'], [['z_1', 'z_2'], ['ℂ', 'ℂ']]).map((d) => d[0]), [1])
check('ギリシャ文字', drawn([raw`\zeta=e^{it}`, raw`\eta=\zeta^2`], [['{zeta}', '{eta}'], ['ℂ', 'ℂ']]), [[1, '@joint({zeta},2,e^(it);{eta},2,{zeta}^(2))']])
check('3 つの文字', drawn(['z=e^{it}', 'w=z^2', 'v=zw'], [['z', 'w', 'v'], ['ℂ', 'ℂ', 'ℂ']]).map((d) => d[0]), [2])
check('複素数と実数', drawn(['z=e^{it}', 's=2t'], [['z', 's'], ['ℂ', 'ℝ']]), [[1, '@joint(z,2,e^(it);s,1,2t)']])
check('スライダーのある式', drawn(['$a', 'z=ae^{it}', W]).map((d) => d[0]), [2])
check('w にも t', drawn(['z=e^{it}', 'w=tz']).length, 1)
check('まとまりごと', drawn(['#1', Z, W, '#2', 'z=t+i', 'w=z^3']).map((d) => d[0]), [2, 5])

// ---- 合わせない（今までの読みのまま）----
untouched([W], C2)
untouched([W])
untouched([Z])
untouched([W, 'z=x+iy'])
untouched([W, 'z=x^2+y^2'])
untouched(['$t', Z, W])
untouched(['$t', Z, W], C2)
untouched(['$z', 'w=z^2t'])
untouched(['z=e^{it}', 'w=e^{2it}'])
untouched(['#1', Z, '#2', W])
untouched(['z=1+i', W], C2)
untouched(['w^2=z^3-z', 'zw=1'], C2)
untouched(['w=z^2', 'w=z^3'], C2)
untouched(['z=e^{2it}'], [['z', 't'], ['ℂ', 'ℝ']])
untouched([raw`z=2e^{it},\ 0\le t\le\pi`, 'z^2+w=1'], C2)
untouched(['z=ae^{ib}', W])
untouched(['f(z)=z^2', 'w=f(z)'])
untouched(['z=wt', 'w=z+t'].slice(0, 1))

// ---- 足りないものを言う ----
const says = (name: string, rows: string[], tuple: Tuple | undefined, ...words: string[]) => {
  const all = hints(rows, tuple)
  check(name, [run(rows, tuple).out.joints.size, all.length > 0, words.filter((w) => !all.some((h) => h.includes(w)))], [0, true, []])
}
says('w が決まらない', [Z], C2, 'w が決まっていない', 'w = … の行を足して')
says('w が方程式', [Z, 'w^2=z'], C2, 'w が決まっていない')
says('z が 2 回', [Z, 'z=3e^{it}', W], C2, 'z を 2 つの行（式 1・式 2）が決めている')
says('z が 2 回（宣言なし）', [Z, W, 'z=t'], undefined, 'z を 2 つの行（式 1・式 3）')
says('媒介変数の名前が違う', ['z=e^{it}', 'w=e^{is}'], C2, '媒介変数の名前が違う', 'z は t', 'w は s')
says('媒介変数の名前が違う（u）', ['z=e^{it}', 'w=e^{iu}'], C2, 'z は t、w は u')
says('片方が止まったまま', ['z=e^{it}', 'w=1+i'], C2, 'w は 止まったまま')
says('極座標の範囲が無い', [raw`z=re^{i\theta}`, 'w=z^3'], undefined, 'r, θ の範囲の行')
says('片方の範囲だけ', [raw`z=re^{i\theta}`, 'w=z^3', raw`0\le r\le1`], C2, 'θ の範囲の行（例: 0 ≤ θ ≤ 1）')
says('積分の文字と重なる', ['z=e^{is}', raw`w=\int_0^1e^{zt}dt`, raw`0\le s\le1`], C2, '積分や和の中の文字 t')
check('互いを使う', drawn(['z=w+t', 'w=z^2'], C2), [])
check('誰が誰と', [...run([Z, W], C2).out.members.values()], ['w（式 2）と合わせて 1 本の曲線（t を動かす）。図は 式 2 の行'])
check('描く行の説明', [...run([Z, W], C2).out.joints.values()].map((j) => j.told), ['z（式 1）と合わせた 1 本の曲線（t を動かす）'])

// ---- 実数の座標: 押したときだけ ----
const X = raw`x=\cos t`
const Y = raw`y=\sin t`
const offer = (...rows: string[]) => [...run(rows).out.offers].map(([id, o]) => [id, o.label, o.rows, o.joined])
check('案内', [offer(X, Y), drawn([X, Y])], [[[1, '(x, y) の 1 本の曲線として描く', [0, 1], false]], []])
check('z も', offer(X, Y, raw`z=\frac t4`), [[2, '(x, y, z) の 1 本の曲線として描く', [0, 1, 2], false]])
check('押した後', [offer(`!${X}`, `!${Y}`), drawn([`!${X}`, `!${Y}`])], [[[1, '別々の式に戻す', [0, 1], true]], [[1, raw`@joint(x,1,cost;y,1,sint)`]]])
check('押した後に z を足す', [offer(`!${X}`, `!${Y}`, raw`z=\frac t4`)[0][1], drawn([`!${X}`, `!${Y}`, raw`z=\frac t4`]).length], ['(x, y, z) の 1 本の曲線として描く', 1])
for (const rows of [['$t', X, Y], [X, raw`y=\sin s`], [X, 'y=x^2'], [X], [X, '#', Y], [X, raw`y=\sin u`], ['x=1', 'y=2'], [`!${X}`, 'y=2']]) check(`案内なし: ${rows.join(' ; ')}`, [offer(...rows), drawn(rows)], [[], []])

// ---- 範囲の行（spanRows.ts）と一緒に ----
const spans = (rows: string[], tuple?: Tuple) => {
  const { list, sliders, out } = run(rows, tuple)
  const r = resolveSpans(list.map((s) => ({ ...s, latex: out.joints.has(s.id) || out.members.has(s.id) ? null : s.latex, figure: out.joints.get(s.id)?.figure })), (n) => sliders.includes(n))
  return { uses: [...r.uses].map(([id, u]) => [id, u.ranges, u.source?.replace(/\s/g, '')]), told: [...r.rows.values()].map((v) => v.info ?? v.error) }
}
check('t の範囲', spans([Z, W, raw`-2\le t\le2`], C2), { uses: [[1, { t: ['-2', '2'] }, '@joint(z,2,2e^(it);w,2,z^(2))']], told: ['t の範囲（(z, w) の曲線に掛けています）'] })
check('円板', spans([raw`z=re^{i\theta}`, 'w=z^3', raw`0\le r\le1`, raw`0\le\theta\le2\pi`]).uses, [[1, { u: ['0', '1'], v: ['0', raw`2\pi`] }, '@joint(z,2,ue^(iv);w,2,z^(3))']])
check('端が別の媒介変数', spans(['z=u+iv', W, raw`0\le u\le1`, raw`0\le v\le u`], C2).uses.map((u) => u[2]), ['@at(@joint(z,2,u+iv;w,2,z^(2)),v,@cases((0)+((u)-(0))*v,(0)<=(u)))'])
check('範囲の行が無ければ、既定の範囲', spans([Z, W], C2).uses, [])

if (failures > 0) throw new Error(`${failures} 件失敗`)
console.log('jointRows: すべて成功')
