<script lang="ts">
  // 回転の設定: 中心の点と、座標の組 (i, j) ごとの回転角（m = max(次元, 5) として mC2 個）
  // 次元が5未満でも、w, w₂ を使った5次元の回転ができる（次元より先の座標は回転のときだけ使う）
  import EditableValue from './EditableValue.svelte'
  import FieldExprLine from './FieldExprLine.svelte'
  import NumberInput from './NumberInput.svelte'
  import { rotKey, type FieldHost } from './fieldExprs'
  import { coordName, prettyName, rotDims } from './params'
  import { rateKey } from './rotationPlay'
  import { observedAxes, setAside } from './ndView'

  interface Props {
    /** 次元 */
    dims: number
    /** 画面の横・奥・縦の軸に表示している座標の番号 */
    axes: number[]
    /** 回転角（度） */
    rotation: number[]
    /** 回転の中心 */
    center: number[]
    onRotate: (rotation: number[], center: number[]) => void
    /** 再生中（角度を自動で動かしている）回転の番号 */
    playing: number[]
    /** 再生の速さの比（座標の組 '0.3' → 比。無ければ 1。決めるのは［射影と断面］の札の［回す］） */
    rates?: Record<string, number>
    onPlay: (k: number) => void
    /** 再生を止める（リセットしたとき） */
    onStop: (ks: number[]) => void
    trailEnabled: boolean
    onTrail: (enabled: boolean) => void
    onClearTrail: () => void
    /**
     * 回転角・中心の欄に書いた式（文書 20 の PF1。鍵は 'rot.01'（座標の組）・'center.2'）。式の間は、その角のスライダーと ▶ を使えなくする
     * （つまみは値に付いていく）。⟲・「回転をリセット」・欄に数を書くと式が外れる。無ければ今までどおり数だけ
     */
    fields?: FieldHost
    /** 4D 以上の空間から見ているときの、その次元（ndView.ts）。見えている座標の組だけを出す（4D は 6 組）。ほかの角は残したまま使わない */
    viewDims?: number
  }
  let { viewDims, dims, axes, rotation, center, onRotate, playing, rates, onPlay, onStop, trailEnabled, onTrail, onClearTrail, fields }: Props = $props()

  /** 最初から見せる回転の数。これより多い分は折りたたむ */
  const SHOW = 6

  /** 回転角と同じ順の座標の組。表示中の軸どうしの組 → 軸と軸でない座標の組 → それ以外 の順に並べ替える */
  const planes = $derived.by(() => {
    const out: { i: number; j: number; k: number; order: number }[] = []
    let k = 0
    const n = rotDims(dims)
    const seen = viewDims === undefined ? null : observedAxes({ axes: axes as [number, number, number] }, viewDims)
    for (let i = 0; i < n; i++) {
      for (let j = i + 1; j < n; j++) {
        const shown = Number(axes.includes(i)) + Number(axes.includes(j))
        if (!seen || (seen.includes(i) && seen.includes(j))) out.push({ i, j, k, order: 2 - shown })
        k++
      }
    }
    return out.sort((a, b) => a.order - b.order || a.k - b.k)
  })
  const nonzero = $derived(planes.filter((p) => (rotation[p.k] ?? 0) !== 0).length)
  /** 0 でないのに、この見方では使わない角 */
  const aside = $derived(viewDims === undefined ? [] : setAside({ axes: axes as [number, number, number], dims }, rotation, viewDims))

  function setAngle(k: number, deg: number) {
    const next = [...rotation]
    next[k] = deg
    onRotate(next, center)
  }

  function setCenter(k: number, v: number) {
    if (!Number.isFinite(v)) return
    const next = [...center]
    next[k] = v
    onRotate(rotation, next)
  }

  /** 1つの回転を 0° に戻す（再生中なら止める。式で決めていれば外す） */
  function resetAngle(p: { i: number; j: number; k: number }) {
    if (playing.includes(p.k)) onStop([p.k])
    if (fields?.of(rotKey(p.i, p.j)).expr !== undefined) fields.of(rotKey(p.i, p.j)).onExpr(null)
    setAngle(p.k, 0)
  }

  /** 式で決めている欄の鍵と名前（欄の下の 1 行。中心 → 回転角の順） */
  const bound = $derived.by(() => {
    if (!fields) return []
    const out: { key: string; label: string }[] = []
    center.forEach((_, k) => out.push({ key: `center.${k}`, label: `中心の ${prettyName(coordName(k))}` }))
    for (const p of [...planes].sort((a, b) => a.k - b.k)) out.push({ key: rotKey(p.i, p.j), label: `${prettyName(coordName(p.i))}${prettyName(coordName(p.j))} の回転角` })
    return out.filter((b) => fields.of(b.key).expr !== undefined)
  })

  function reset() {
    const shown = planes.map((p) => p.k)
    const moving = playing.filter((k) => shown.includes(k))
    if (moving.length > 0) onStop(moving) // リセットしたら再生も止める
    for (const b of bound) fields?.of(b.key).onExpr(null) // 式で決めている角・中心も外す
    onRotate(
      rotation.map((a, k) => (shown.includes(k) ? 0 : a)), // 見えていない組の角は残す
      center.map(() => 0),
    )
  }
</script>

{#snippet plane(p: { i: number; j: number; k: number })}
  {@const f = fields?.of(rotKey(p.i, p.j))}
  {@const byExpr = f?.expr !== undefined}
  <div class="plane">
    <span class="name">{prettyName(coordName(p.i))}{prettyName(coordName(p.j))}</span>
    <input
      type="range"
      min="-180"
      max="180"
      step="1"
      value={rotation[p.k]}
      disabled={byExpr}
      title={byExpr ? '欄の式で決めています（欄に数を書くと式が外れます）' : undefined}
      aria-label="{coordName(p.i)}{coordName(p.j)} 平面の回転角"
      oninput={(e) => setAngle(p.k, e.currentTarget.valueAsNumber)}
    />
    <span class="value">
      <EditableValue
        value={rotation[p.k]}
        suffix="°"
        chars={6}
        format={(v) => String(Number(v.toFixed(1)))}
        label="{coordName(p.i)}{coordName(p.j)} 平面の回転角（度）"
        onChange={(v) => setAngle(p.k, v)}
        expr={f?.expr}
        onExpr={f?.onExpr}
        exprState={f?.state}
      />
    </span>
    <button
      class="play"
      class:on={playing.includes(p.k)}
      disabled={byExpr}
      onclick={() => onPlay(p.k)}
      aria-label="{coordName(p.i)}{coordName(p.j)} の回転を{playing.includes(p.k) ? '止める' : '再生する'}"
      title={byExpr ? '欄の式で決めています（欄に数を書くと式が外れます）' : playing.includes(p.k) ? '止める' : `回し続ける${rates?.[rateKey(p.i, p.j)] !== undefined ? `（速さ ${rates[rateKey(p.i, p.j)]} 倍）` : ''}`}>{playing.includes(p.k) ? '❚❚' : '▶'}</button
    >
    <button
      class="play"
      disabled={rotation[p.k] === 0 && !playing.includes(p.k) && !byExpr}
      onclick={() => resetAngle(p)}
      aria-label="{coordName(p.i)}{coordName(p.j)} の回転を 0° に戻す"
      title={byExpr ? '式を外して 0° に戻す' : '0° に戻す（再生も止める）'}>⟲</button
    >
  </div>
{/snippet}

<div class="rotation">
  <p class="status">{planes.length} 通りの回転{nonzero > 0 ? `（${nonzero} 個を回転中）` : ''}{aside.length > 0 ? `・${viewDims}D では使わない角 ${aside.length} 個は保存したまま` : ''}</p>
  <div class="trail-controls">
    <label>
      <input type="checkbox" checked={trailEnabled} onchange={(e) => onTrail(e.currentTarget.checked)} />
      回転の軌跡を表示
    </label>
    <!-- 常に置いて、軌跡を出していない間は押せなくする（出し入れで段の高さが変わり、押したチェックが 4 px 動いていた。#265） -->
    <button class="reset" disabled={!trailEnabled} onclick={onClearTrail}>軌跡を消す</button>
  </div>

  <div class="center">
    <span class="label">中心</span>
    {#each center as c, k (k)}
      {@const f = fields?.of(`center.${k}`)}
      <div class="c" class:extra={k >= dims}>
        <span class="cname">{prettyName(coordName(k))}</span>
        <NumberInput value={c} label="回転の中心の {coordName(k)} 座標" onChange={(v) => setCenter(k, v)} expr={f?.expr} onExpr={f?.onExpr} exprState={f?.state} />
      </div>
    {/each}
  </div>

  <div class="planes">
    {#each planes.slice(0, SHOW) as p (p.k)}
      {@render plane(p)}
    {/each}
  </div>
  {#if planes.length > SHOW}
    <details class="more">
      <summary>ほかの {planes.length - SHOW} 通り</summary>
      <div class="planes">
        {#each planes.slice(SHOW) as p (p.k)}
          {@render plane(p)}
        {/each}
      </div>
    </details>
  {/if}
  {#if dims < 5}
    <p class="hint">
      {dims === 3 ? 'w と w₂' : 'w₂'} は回転のときだけ使う座標です。
      陰関数・陽関数はその方向にまっすぐ伸びた形、媒介変数表示はその成分が 0 の形として回します。
    </p>
  {/if}
  <p class="hint">
    「xy」は x と y の平面での回転（x 軸から y 軸の向きが正）。中心の点の周りに、xy, xz, …, yz, … の
    座標の番号順に回します（回転の順番で結果が変わるため）。
  </p>
  <button class="reset" onclick={reset}>回転をリセット</button>
  <!--
    式で決めている角・中心の値と誤り（文書 20 の D4・D5）。パネルの一番下に置く（誤りの行は狭い幅で 2 行になり、ボタンを押して値の行に
    なると 1 行に縮むので、下に操作があると動く）
  -->
  {#if fields}
    {#each bound as b (b.key)}
      <FieldExprLine label={b.label} latex={fields.of(b.key).expr ?? ''} state={fields.of(b.key).state} onAddSlider={fields.onAddSlider} listNote={fields.listNote} twoLines />
    {/each}
  {/if}
</div>

<style>
  .trail-controls,
  .trail-controls label {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
    align-items: center;
  }
  .trail-controls {
    margin: 6px 0 10px;
    font-size: 13px;
  }
  .status {
    margin: 0 0 4px;
    font-size: 12px;
    color: var(--muted);
  }
  .more summary {
    cursor: pointer;
    color: var(--muted);
    padding: 4px 0;
  }
  .center {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px;
    margin: 6px 0;
  }
  .center .c {
    display: flex;
    align-items: center;
    gap: 3px;
    min-width: 0;
    max-width: 100%;
  }
  .center .c :global(.num) {
    width: 4.5em;
  }
  .extra {
    opacity: 0.6;
  }
  .label {
    font-size: 12px;
    color: var(--muted);
  }
  .cname,
  .name {
    font: italic 15px 'Times New Roman', serif;
  }
  .rotation {
    /* 回転の並べ方を、この枠の幅で決める（下の @container） */
    container-type: inline-size;
  }
  .plane {
    display: grid;
    grid-template-columns: 2.6em minmax(0, 1fr) auto 24px 24px;
    align-items: center;
    column-gap: 8px;
  }
  .plane + .plane {
    margin-top: 4px;
  }
  @container (max-width: 300px) {
    .plane {
      grid-template-columns: auto minmax(0, 1fr) 24px 24px;
      gap: 2px 4px;
    }
    .plane input {
      grid-column: 1 / -1;
      grid-row: 2;
    }
    .plane + .plane {
      margin-top: 6px;
    }
  }
  .plane input {
    width: 100%;
    min-width: 0;
    margin: 0;
  }
  .value {
    font: 12px var(--mono);
    color: var(--muted);
    text-align: right;
  }
  .value :global(.ev) {
    max-width: 100%;
  }
  .value :global(.field) {
    min-width: 0;
  }
  .play {
    width: 24px;
    height: 22px;
    padding: 0;
    border: 1px solid var(--border-strong);
    border-radius: 5px;
    background: var(--bg);
    color: var(--muted);
    font-size: 10px;
    cursor: pointer;
  }
  .play:disabled {
    opacity: 0.35;
    cursor: default;
  }
  .play.on {
    background: #2d70b3;
    border-color: #2d70b3;
    color: #fff;
  }
  .more {
    margin-top: 6px;
  }
  .more summary {
    font-weight: normal;
    font-size: 12px;
  }
  .hint {
    margin: 6px 0;
    font-size: 11px;
    color: var(--muted);
  }
  .reset {
    padding: 4px 10px;
    border: 1px solid var(--border-strong);
    border-radius: 6px;
    background: var(--bg);
    color: var(--text);
    font-size: 12px;
    cursor: pointer;
  }
  .reset:disabled {
    color: var(--muted);
    cursor: default;
    opacity: 0.6;
  }
</style>
