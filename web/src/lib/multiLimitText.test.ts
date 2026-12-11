// multiLimitText.ts のテスト（多変数の極限の結果の読み取りと文。文書 2 の X0）。実行: npm test
import { approachText, multiLimitInfo, multiLimitProof, multiLimitSummary, multiRadialInfo, pathValueText, radialNote } from './multiLimitText.ts'

let failures = 0
function check(name: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) !== JSON.stringify(want)) {
    failures++
    console.log(`NG  ${name}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
  }
}

/** 計算エンジンの並び（MeshResult::multi_limit）を作る。paths は [直線か, 状態, 値] */
function flat(point: number[], code: number, value: number, a: number, b: number, paths: [boolean, number, number][]): number[] {
  const out = [point.length, ...point, code, value, a, b, paths.length]
  for (const [line, state, v] of paths) out.push(line ? 1 : 2, 0, 0, 0, 0, 0, state, v)
  return out
}

// xy/(x² + y²): y = 0 で 0、y = x で 0.5 → 存在しない
{
  const r = multiLimitInfo(flat([0, 0], 2, NaN, 0, 1, [[true, 1, 0], [true, 1, 0.5], [false, 1, 0]]), 'x,y', 'y = 0（x > 0）\ny = x（x > 0）\ny = x²（x > 0）')!
  check('読み取り: 変数', r.vars, ['x', 'y'])
  check('読み取り: 判定', r.verdict, 'differ')
  check('読み取り: 経路', r.paths.map((p) => [p.text, p.kind, p.state.kind]), [
    ['y = 0（x > 0）', 'line', 'finite'],
    ['y = x（x > 0）', 'line', 'finite'],
    ['y = x²（x > 0）', 'power', 'finite'],
  ])
  const s = multiLimitSummary(r)
  check('存在しない: 結論', s.headline, '極限は存在しません')
  check('存在しない: 根拠', s.reason, 'y = 0（x > 0） に沿うと 0、y = x（x > 0） に沿うと 0.5')
  check('存在しない: 値は出さない', s.exists, false)
  check('近づく先', approachText(r), '(x, y) → (0, 0)')
}

// どの経路でも 1 → 「近づいて見えます」（「存在します」とは言わない）
{
  const r = multiLimitInfo(flat([1, 2], 1, 1, -1, -1, [[true, 1, 1], [true, 1, 1], [false, 5, NaN]]), 'x,y', 'a\nb\nc')!
  const s = multiLimitSummary(r)
  check('近づいて見える: 結論', s.headline, 'どの経路でも 1 に近づいて見えます')
  check('近づいて見える: 言い切らない', s.notes[0], '数値では、存在するとは言い切れません（調べた経路 2 本）')
  check('近づいて見える: 数えない経路', s.notes[1].startsWith('標本が取れない経路 1 本'), true)
  check('近づいて見える: 「存在します」と言わない', [s.headline, s.reason, ...s.notes].some((t) => t?.includes('存在します')), false)
  check('近づく先（ずらした点）', approachText(r), '(x, y) → (1, 2)')
}

// 発散・振動・判定できない
{
  const inf = multiLimitSummary(multiLimitInfo(flat([0, 0], 4, Infinity, -1, -1, [[true, 2, Infinity]]), 'x,y', 'a')!)
  check('発散', inf.headline, 'どの経路でも +∞ に発散して見えます')
  const osc = multiLimitSummary(multiLimitInfo(flat([0, 0], 3, NaN, 0, -1, [[true, 3, NaN]]), 'x,y', 'y = 0（x > 0）')!)
  check('振動', [osc.headline, osc.reason], ['極限は存在しません', 'y = 0（x > 0） に沿うと振動します'])
  const unknown = multiLimitSummary(multiLimitInfo(flat([0, 0], 0, NaN, -1, -1, [[true, 5, NaN], [true, 5, NaN]]), 'x,y', 'a\nb')!)
  check('判定できない', [unknown.headline, unknown.reason], ['判定できません', 'どの経路でも、点の近くの値が計算できません'])
  const mixed = multiLimitSummary(multiLimitInfo(flat([0, 0], 0, 0, -1, -1, [[true, 1, 0], [true, 0, NaN]]), 'x,y', 'a\nb')!)
  check('判定できない経路がある', mixed.reason, '判定できない経路が 1 本あります（判定できた経路はどれも ≈ 0）')
  const ab = multiLimitSummary(multiLimitInfo(flat([0, 0], 2, NaN, 0, 1, [[true, 1, 0], [true, 2, -Infinity]]), 'x,y', 'a\nb')!)
  check('有限と発散', ab.reason, 'a に沿うと 0、b に沿うと −∞ に発散')
}

check('経路の値の文', [pathValueText({ kind: 'finite', value: 0.5 }), pathValueText({ kind: 'infinite', value: -Infinity }), pathValueText({ kind: 'oscillating' }), pathValueText({ kind: 'unknown' })], [
  '≈ 0.5',
  '−∞ に発散',
  '振動',
  '判定できません',
])
check('多変数の極限の行でない', multiLimitInfo([], '', ''), undefined)

// ---- 文書 2 の X4: 中身を標本ごとに計算した（積分・Σ を含む）。並びの最後に 0 命令列・1 標本ごと・2 打ち切り ----
{
  const plain = multiLimitInfo(flat([0, 0], 1, 1, -1, -1, [[true, 1, 1]]), 'x,y', 'a')!
  check('標本: 最後の数が無い・0 は命令列', [plain.sampling, multiLimitInfo([...flat([0, 0], 1, 1, -1, -1, [[true, 1, 1]]), 0], 'x,y', 'a')!.sampling], ['program', 'program'])
  const looks = multiLimitSummary(multiLimitInfo([...flat([0, 0], 1, 1, -1, -1, [[true, 1, 1], [false, 1, 1]]), 1], 'x,y', 'a\nb')!)
  check('標本ごと: 結論は今までどおり', looks.headline, 'どの経路でも 1 に近づいて見えます')
  check('標本ごと: 経路を減らしたと添える', looks.notes.includes('中身に積分・Σ があるので、標本ごとに計算しました（経路を減らし、円の上の差の最大は調べていません）'), true)
  const cut = multiLimitSummary(multiLimitInfo([...flat([0, 0], 0, 1, -1, -1, [[true, 1, 1], [true, 0, NaN]]), 2], 'x,y', 'a\nb')!)
  check('打ち切り: 結論と理由', [cut.headline, cut.reason], ['判定できません', '中身の計算が重く、計算量の上限（標本の数・2 秒）で経路を調べるのを打ち切りました（調べ終えた経路はどれも ≈ 1）'])
}

// ---- 文書 2 の X1: 極座標の円の上の差の最大 ----
/** 円の上の差の最大の並び（MeshResult::multi_limit_radial）。levels は [r, M, θ] */
function radialFlat(state: number, limit: number, p: number, c: number, traced: number, usable: number, levels: [number, number, number][]): number[] {
  return [state, limit, p, c, traced, levels.length, usable, 4, ...levels.flat()]
}
{
  const levels: [number, number, number][] = [[0.25, 6.5e-4, 0], [0.125, 4.1e-5, 0], [0.0625, 2.5e-6, NaN]]
  const q = multiRadialInfo(radialFlat(1, 1, 4, 0.16666, -1, 2, levels), new Float32Array(12))!
  check('円の上: 読み取り', [q.state, q.limit, q.p, q.usable, q.radii, q.sup.length, q.grid?.length], ['shrinks', 1, 4, 2, [0.25, 0.125, 0.0625], 3, 12])
  check('円の上: 格子の数が合わなければ持たない', multiRadialInfo(radialFlat(1, 1, 4, 0.16666, -1, 2, levels), new Float32Array(5))?.grid, undefined)
  check('円の上: 調べていない', multiRadialInfo([0, NaN, NaN, NaN, -1, 0, 0, 720]), undefined)
  check('円の上: 多変数の極限の行でない', multiRadialInfo([]), undefined)

  // 縮む: 近づいて見える結論に、M(r) ≈ C r^p を添える
  const looks = multiLimitInfo(flat([0, 0], 1, 1, -1, -1, [[true, 1, 1], [true, 1, 1]]), 'x,y', 'a\nb')!
  looks.radial = q
  const s = multiLimitSummary(looks)
  check('円の上: 縮む', s.notes.includes('円の上の差の最大も M(r) ≈ 0.167 r^4.00 で縮んで見えます'), true)
  check('円の上: 縮む（精度の下限）', radialNote({ ...looks, radial: { ...q, p: NaN } }), '円の上の差の最大も、計算の精度の中で 0 です')

  // 縮まない: 追った経路が根拠（x⁵y/(x¹⁰ + y²)）
  const differ = multiLimitInfo(flat([0, 0], 2, NaN, 0, 2, [[true, 1, 0], [true, 1, 0], [false, 1, 0.5]]), 'x,y', 'y = 0（x > 0）\ny = x（x > 0）\ny ≈ 1.00 x^5.00（x > 0）')!
  differ.paths[2] = { ...differ.paths[2], kind: 'traced' }
  differ.radial = multiRadialInfo(radialFlat(2, 0, NaN, NaN, 2, 3, [[0.25, 0.5, 0], [0.125, 0.5, 0], [0.0625, 0.5, 0]]))
  const d = multiLimitSummary(differ)
  check('円の上: 縮まない（根拠）', d.reason, 'y = 0（x > 0） に沿うと 0、y ≈ 1.00 x^5.00（x > 0） に沿うと 0.5')
  check('円の上: 縮まない（添え書き）', d.notes, ['円の上の差の最大 M(r) が ≈ 0.5 のまま縮みません。山の頂上を追った経路で、違う値が見つかりました'])
  // 経路で違う値が先に見つかっているとき（x³y/(x⁶ + y²)）は、追った経路も添える
  const known = { ...differ, b: 1 }
  check('円の上: 縮まない（経路で見つかっている）', radialNote(known), '円の上の差の最大 M(r) が ≈ 0.5 のまま縮みません（山の頂上を追った経路: y ≈ 1.00 x^5.00（x > 0） に沿うと 0.5）')
  check('円の上: 追った経路の種類', multiLimitInfo([2, 0, 0, 2, NaN, 0, 1, 1, 3, 0, 1, 1, 5, 0, 1, 0.5], 'x,y', 't')!.paths[0].kind, 'traced')

  // どの経路でも同じ値なのに、円の上で縮まない・確かめられない → 判定できない（「近づいて見えます」と言わない）
  const unknown = multiLimitInfo(flat([0, 0], 0, 0, -1, -1, [[true, 1, 0], [true, 1, 0]]), 'x,y', 'a\nb')!
  unknown.radial = multiRadialInfo(radialFlat(3, 0, NaN, NaN, -1, 2, levels))
  const u = multiLimitSummary(unknown)
  check('円の上: はっきりしない', [u.headline, u.reason, u.notes], [
    '判定できません',
    'どの経路でも ≈ 0 ですが、円の上の差の最大が縮むか確かめられません',
    ['円の上の差の最大 M(r) が縮むか、数値では確かめられません'],
  ])
  check('円の上: 「存在します」と言わない', [s.headline, s.reason, ...s.notes, u.headline, u.reason, ...u.notes].some((t) => t?.includes('存在します')), false)

  // 標本ごとに計算した中身（文書 2 の X4）: 円の上を間引いて調べた。縮んで見えても結論は「近づいて見えます」のまま、粗く調べたと添える
  const coarse = multiLimitInfo([...flat([0, 0], 1, 1, -1, -1, [[true, 1, 1], [true, 1, 1]]), 1], 'x,y', 'a\nb')!
  coarse.radial = q
  const cs = multiLimitSummary(coarse)
  check('間引いた円の上: 縮む', [cs.headline, cs.notes], [
    'どの経路でも 1 に近づいて見えます',
    [
      '数値では、存在するとは言い切れません（調べた経路 2 本）',
      '円の上の差の最大は粗く調べました（4 点 × 3 段）。M(r) ≈ 0.167 r^4.00 で縮んで見えます',
      '中身に積分・Σ があるので、標本ごとに計算しました（経路を減らしています）',
    ],
  ])
  const cd = multiLimitSummary({ ...differ, sampling: 'sampled' })
  check('間引いた円の上: 縮まない', [cd.headline, cd.notes], [
    '極限は存在しません',
    ['円の上の差の最大は粗く調べました（4 点 × 3 段）。M(r) が ≈ 0.5 のまま縮みません。山の頂上を追った経路で、違う値が見つかりました', '中身に積分・Σ があるので、標本ごとに計算しました（経路を減らしています）'],
  ])
  check('間引いた円の上: はっきりしない', radialNote({ ...unknown, sampling: 'sampled' }), '円の上の差の最大は粗く調べました（4 点 × 3 段）。M(r) が縮むか、数値では確かめられません')
}

// ---- 文書 8 の LM3: 厳密な判定（行の厳密値）があれば「（証明つき）」。行は足さずに置き換える ----
{
  check('証明: 厳密値から読む', [
    multiLimitProof({ kind: 'found', latex: '0', inputLatex: '', engine: '0', approx: [0, 0], digits: '', addable: false }),
    multiLimitProof({ kind: 'notExist', reason: '$y=0$ に沿うと $0$' }),
    multiLimitProof({ kind: 'guess', latex: '0', inputLatex: '', engine: '0', approx: [0, 0], digits: '' }),
    multiLimitProof({ kind: 'notFound', reason: '' }),
    multiLimitProof({ kind: 'computing' }),
    multiLimitProof(undefined),
  ], [{ kind: 'exists' }, { kind: 'notExist', reason: '$y=0$ に沿うと $0$' }, null, null, null, null])

  // x²y/(x² + y²): 数値は「近づいて見えます」、厳密に 0 → 「存在します（証明つき）」。言い切れないの文を置き換える
  const looks = multiLimitInfo(flat([0, 0], 1, 0, -1, -1, [[true, 1, 0], [false, 1, 0], [false, 5, NaN]]), 'x,y', 'a\nb\nc')!
  const plain = multiLimitSummary(looks)
  const ex = multiLimitSummary(looks, { kind: 'exists' })
  check('証明: 存在する', [ex.headline, ex.reason, ex.exists], ['極限は存在します（証明つき）', null, true])
  check('証明: 存在する・行の数は同じ', [ex.notes.length, ex.notes[0], ex.notes.slice(1)], [plain.notes.length, '厳密な計算で示しました（値は下の厳密値）', plain.notes.slice(1)])
  check('証明なし: 今までどおり', multiLimitSummary(looks, null), plain)

  // 細い山（x⁵y/(x¹⁰ + y²)）: 数値は「近づいて見えます」でも、厳密な経路で存在しない
  const thin = multiLimitSummary(looks, { kind: 'notExist', reason: '$y=mx$ に沿うと $0$、$y=x^{5}$ に沿うと $\\frac{1}{2}$' })
  check('証明: 数値が見逃した経路', [thin.headline, thin.exists, thin.notes[0], thin.notes.length], ['極限は存在しません（証明つき）', false, '厳密な計算で、極限が無いことを示しました（理由は下）', plain.notes.length])

  // xy/(x² + y²): 数値でも違う値 → 結論だけ「（証明つき）」、数値の経路の根拠はそのまま
  const differ = multiLimitInfo(flat([0, 0], 2, NaN, 0, 1, [[true, 1, 0], [true, 1, 0.5]]), 'x,y', 'y = 0\ny = x')!
  const dn = multiLimitSummary(differ, { kind: 'notExist', reason: '…' })
  check('証明: 違う値', [dn.headline, dn.reason, dn.exists], ['極限は存在しません（証明つき）', 'y = 0 に沿うと 0、y = x に沿うと 0.5', false])
  // 数値で違う値なのに「存在する」→ 食い違い。数値の言葉のまま（存在しない極限を「存在します」と言わない）
  check('食い違い: 言い切らない', multiLimitSummary(differ, { kind: 'exists' }), multiLimitSummary(differ))

  // 1/(x² + y²): 数値は「発散して見えます」、厳密に +∞ に発散
  const inf = multiLimitInfo(flat([0, 0], 4, Infinity, -1, -1, [[true, 2, Infinity]]), 'x,y', 'a')!
  const pinf = multiLimitSummary(inf, { kind: 'notExist', reason: '+∞ に発散します' })
  check('証明: 発散', [pinf.headline, pinf.notes[0]], ['+∞ に発散します（証明つき）', '厳密な計算で示しました'])
  const other = multiLimitSummary(inf, { kind: 'notExist', reason: '$y=0$ に沿うと $0$、$y=x$ に沿うと $+\\infty$ に発散' })
  check('証明: 発散の向きと違う理由', [other.headline, other.notes[0]], ['極限は存在しません（証明つき）', '厳密な計算で、極限が無いことを示しました（理由は下）'])

  // 判定できない（数値）: 根拠の文を厳密な判定の文に置き換える
  const unknown = multiLimitInfo(flat([0, 0], 0, 0, -1, -1, [[true, 1, 0], [true, 0, NaN]]), 'x,y', 'a\nb')!
  check('証明: 数値で判定できない・存在する', [multiLimitSummary(unknown, { kind: 'exists' }).headline, multiLimitSummary(unknown, { kind: 'exists' }).reason], ['極限は存在します（証明つき）', '厳密な計算で示しました（値は下の厳密値）'])
  check('証明: 数値で判定できない・存在しない', multiLimitSummary(unknown, { kind: 'notExist', reason: '…' }).reason, '厳密な計算で、極限が無いことを示しました（理由は下）')
  // 円の上で L から離れた所が残る（数値）のに「存在する」→ 食い違い
  const stays = { ...looks, verdict: 'unknown' as const, radial: { state: 'stays' as const, limit: 0, p: NaN, c: NaN, traced: -1, radii: [0.1], sup: [0.5], tops: [0], usable: 1, angles: 8 } }
  check('食い違い: 円の上で縮まない', multiLimitSummary(stays, { kind: 'exists' }).headline, multiLimitSummary(stays).headline)
}

if (failures > 0) throw new Error(`${failures} 件失敗`)
console.log('multiLimitText.ts: すべて成功')
