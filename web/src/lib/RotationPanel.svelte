<script lang="ts">
  // 回転の設定: 中心の点と、座標の組 (i, j) ごとの回転角（m = max(次元, 5) として mC2 個）
  // 次元が5未満でも、w, w₂ を使った5次元の回転ができる（次元より先の座標は回転のときだけ使う）
  import EditableValue from './EditableValue.svelte'
  import NumberInput from './NumberInput.svelte'
  import { coordName, prettyName, rotDims } from './params'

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
    onPlay: (k: number) => void
    /** 再生を止める（リセットしたとき） */
    onStop: (ks: number[]) => void
    trailEnabled: boolean
    onTrail: (enabled: boolean) => void
    onClearTrail: () => void
  }
  let { dims, axes, rotation, center, onRotate, playing, onPlay, onStop, trailEnabled, onTrail, onClearTrail }: Props = $props()

  /** 最初から見せる回転の数。これより多い分は折りたたむ */
  const SHOW = 6

  /** 回転角と同じ順の座標の組。表示中の軸どうしの組 → 軸と軸でない座標の組 → それ以外 の順に並べ替える */
  const planes = $derived.by(() => {
    const out: { i: number; j: number; k: number; order: number }[] = []
    let k = 0
    const n = rotDims(dims)
    for (let i = 0; i < n; i++) {
      for (let j = i + 1; j < n; j++) {
        const shown = Number(axes.includes(i)) + Number(axes.includes(j))
        out.push({ i, j, k: k++, order: 2 - shown })
      }
    }
    return out.sort((a, b) => a.order - b.order || a.k - b.k)
  })
  const nonzero = $derived(rotation.filter((a) => a !== 0).length)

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

  /** 1つの回転を 0° に戻す（再生中なら止める） */
  function resetAngle(k: number) {
    if (playing.includes(k)) onStop([k])
    setAngle(k, 0)
  }

  function reset() {
    if (playing.length > 0) onStop([...playing]) // リセットしたら再生も止める
    onRotate(
      rotation.map(() => 0),
      center.map(() => 0),
    )
  }
</script>

{#snippet plane(p: { i: number; j: number; k: number })}
  <div class="plane">
    <span class="name">{prettyName(coordName(p.i))}{prettyName(coordName(p.j))}</span>
    <input
      type="range"
      min="-180"
      max="180"
      step="1"
      value={rotation[p.k]}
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
      />
    </span>
    <button
      class="play"
      class:on={playing.includes(p.k)}
      onclick={() => onPlay(p.k)}
      aria-label="{coordName(p.i)}{coordName(p.j)} の回転を{playing.includes(p.k) ? '止める' : '再生する'}"
      title={playing.includes(p.k) ? '止める' : '回し続ける'}>{playing.includes(p.k) ? '❚❚' : '▶'}</button
    >
    <button
      class="play"
      disabled={rotation[p.k] === 0 && !playing.includes(p.k)}
      onclick={() => resetAngle(p.k)}
      aria-label="{coordName(p.i)}{coordName(p.j)} の回転を 0° に戻す"
      title="0° に戻す（再生も止める）">⟲</button
    >
  </div>
{/snippet}

<div class="rotation">
  <p class="status">{planes.length} 通りの回転{nonzero > 0 ? `（${nonzero} 個を回転中）` : ''}</p>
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
      <div class="c" class:extra={k >= dims}>
        <span class="cname">{prettyName(coordName(k))}</span>
        <NumberInput value={c} label="回転の中心の {coordName(k)} 座標" onChange={(v) => setCenter(k, v)} />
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
