// 多変数関数の定義の行の見方（multiRow.ts）のテスト。実行: npm test -- multiRow
import { levelsFrom, multiChoices, multiPlot, multiSourceOf, multiText, newMultiRow, paintFrom, paintPoints, samplePoints, savedMultiRow } from './multiRow.ts'

let failures = 0
function check(name: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) !== JSON.stringify(want)) {
    failures++
    console.log(`NG  ${name}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
  }
}
const R = String.raw
const type = (latex: string) => {
  const s = multiSourceOf(latex)
  return s && [s.name, s.args.length, s.outs]
}
check('3 変数の関数', type(R`f\left(x,y,z\right)=x^2+y^2-z^2`), ['f', 3, 1])
check('4 変数の関数', type(R`f(x,y,z,w)=xw`), ['f', 4, 1])
check('ほかの文字の引数', type(R`g\left(a,b,c\right)=a^2+b^2+c^2`), ['g', 3, 1])
check('番号の引数', type(R`f\left(x_1,x_2,x_3,x_4\right)=x_1x_2+x_3x_4`), ['f', 4, 1])
check('2 つの成分', type(R`F\left(x,y,z\right)=\left(x^2+y^2,z\right)`), ['F', 3, 2])
check('平面から空間へ', type(R`F\left(x,y\right)=\left(x\cos y,x\sin y,y\right)`), ['F', 2, 3])
check('括弧で始まる積は、数', type(R`f\left(x,y,z\right)=\left(x+y\right)\left(z+1\right)`), ['f', 3, 1])
for (const no of [R`f\left(x\right)=x^2`, R`f\left(x,y\right)=x^2`, R`F\left(x,y\right)=\left(-y,x\right)`, R`S\left(u,v\right)=\left(u,v,uv\right)`, R`x^2+y^2+z^2=1`, R`f\left(x,y,z\right)<1`, R`A\left(x,y,z\right)=\left\{t\mid t<x\right\}`, R`f\left(1,2,3\right)=4`])
  check(`帯を出さない ${no}`, type(no), null)

const plot = (latex: string, patch: object) => {
  const s = multiSourceOf(latex)!
  return multiPlot(s, { ...newMultiRow(s), ...patch }, () => 7)
}
const f3 = R`f(x,y,z)=x^2+y^2-z^2`
check('打ったときは、値の透かし', [plot(f3, {}), newMultiRow(multiSourceOf(f3)!).view], ['f(x,y,z)', 'shells'])
check('等値面', plot(f3, { view: 'level' }), 'f(x,y,z)=7')
check('等値面の値', plot(f3, { view: 'level', c: [-2] }), 'f(x,y,z)=-2')
check('霧', plot(f3, { view: 'fog' }), 'f(x,y,z)')
check('外す', plot(f3, { view: 'off' }), null)
check('大きさの等値面', plot(R`F(x,y,z)=(x^2+y^2,z)`, { view: 'level', norm: true, c: [null, null, 2] }), 'abs(F(x,y,z))=2')
check('大きさの霧（4 変数）', plot(R`F(x,y,z,w)=(xw,yw,zw)`, { view: 'fog', norm: true, at: [2] }), 'abs(F(x,y,z,2))')
check('大きさの高さ（2 変数）', plot(R`F(x,y)=(x\cos y,x\sin y,y)`, { view: 'surface', norm: true }), 'z=abs(F(x,y))')
check('1 つの値の関数に、大きさの図は無い', plot(f3, { view: 'level', norm: true, c: [3] }), 'f(x,y,z)=3')
check('大きさの文', multiText(multiSourceOf(R`F(x,y,z)=(x^2+y^2,z)`)!, { view: 'level', norm: true, c: [], at: [], part: 0 }), '|F| = c の点の集合（逆像）')
check('大きさの保存', savedMultiRow({ view: 'fog', norm: true, c: [], at: [], part: 0, probe: [1, 2, 'x'] }), { view: 'fog', c: [], at: [], part: 0, norm: true })
check('点の保存', savedMultiRow({ view: 'fog', norm: 1, c: [], at: [], part: 0, probe: [1, 2, 3] }), { view: 'fog', c: [], at: [], part: 0, probe: [1, 2, 3] })
check('その型に無い見方', plot(f3, { view: 'curve' }), null)
check('4 つ目を決める', plot(R`f(x,y,z,w)=xw`, { view: 'level', at: [-0.5], c: [1] }), 'f(x,y,z,(-0.5))=1')
const pair = R`F(x,y,z)=(x^2+y^2,z)`
check('ベクトル場の図がある型は、そのまま', plot(pair, {}), null)
check('交線', plot(pair, { view: 'curve', c: [1, null] }), 'F(x,y,z)=(1,7)')
check('成分', plot(pair, { view: 'level', part: 1, c: [null, 2] }), 'F(x,y,z)*(0,1)=2')
check('曲面（打ったとき）', plot(R`F(x,y)=(x\cos y,x\sin y,y)`, {}), 'F(u,v)')
check('4 変数の場', plot(R`F(x,y,z,w)=(xw,yw,zw)`, { at: [2] }), 'F(x,y,z,2)')
check('4 変数・4 成分', multiChoices(multiSourceOf(R`V(x,y,z,w)=(-y,x,-w,z)`)!).map((c) => c.label), ['成分 1', '成分 2', '成分 3', '成分 4'])

const curve = R`p\left(s\right)=\left(\cos s,\sin s,\cos2s,\sin2s\right)`
check('4 成分の曲線', type(curve), ['p', 1, 4])
check('3 成分の曲線・座標の関数は、今までどおり', [type(R`p(t)=(\cos t,\sin t,t)`), type(R`p(x)=(x,x,x,x)`)], [null, null])
check('曲線は、色を外しても描く', [plot(curve, {}), plot(curve, { view: 'off' })], ['p(t)', 'p(t)'])
check('5 成分の曲線の、5 つ目を色に', plot(R`q(s)=(s,2,3,4,s^2)`, { view: 'path', part: 4 }), '(@at(s,s,t),@at(2,s,t),@at(3,s,t),@at(s^(2),s,t))')
check('曲線の文', multiText(multiSourceOf(curve)!, newMultiRow(multiSourceOf(curve)!)), '成分 1〜3 の曲線（射影）、色 = 成分 4')
check('色の範囲', paintFrom(Array.from({ length: 320 }, (_, k) => k)), [16, 300])
check('色の範囲を決められない', paintFrom([1, 1, 1]), null)
check('色の点は箱の中', paintPoints([[0, 1], [0, 1], [0, 1]]).every((p) => p.every((v) => v > 0 && v < 1)), true)

check('見本の点は箱の中で、同じ点が無い', [new Set(samplePoints([[-5, 5], [-5, 5], [0, 1]]).map(String)).size, samplePoints([[-5, 5], [-5, 5], [0, 1]]).every((p) => p[2] > 0 && p[2] < 1)], [54, true])
check('初めの値', levelsFrom([-9, 1, 4.4, NaN, 30]), { c: 4, lo: -9, hi: 30 })
check('狭い範囲', levelsFrom([0.011, 0.012, 0.013])!.c, 0.012)
check('いつも同じ値', levelsFrom([3, 3, 3]), { c: 3, lo: 2, hi: 4 })
check('値が無い', levelsFrom([NaN]), null)
check('保存', savedMultiRow({ view: 'level', c: [1, 'x'], at: [2, null], part: -1 }), { view: 'level', c: [1, null], at: [2, 0], part: 0 })
check('壊れた保存', [savedMultiRow({ view: 'zz' }), savedMultiRow(3)], [undefined, undefined])
if (failures > 0) throw new Error(`${failures} 件失敗`)
console.log('multiRow: すべて成功')
