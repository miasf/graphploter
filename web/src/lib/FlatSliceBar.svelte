<script lang="ts">
  // 2D の断面の平面のボタンと、位置のスライダー・▶（往復）・速さ・⟲（文書 10 の SL2。2.4・D7・D14）。
  // 平面のボタンは、今の軸の名前で「xy」「yz」「zx」。投影のときは平面のボタンだけ出す。
  // スライダーは刻みを付けない（step="any"。表示する数だけ丸める）。数は押して書き換えられる（範囲の外の値も入れられる）
  import EditableValue from './EditableValue.svelte'
  import { FLAT_PLAY_SECONDS, FLAT_SPEEDS, planeName, type FlatPlane } from './flatSlice'

  interface Props {
    /** 設定の（横, 奥, 縦）の座標の名前（表示用に整えたもの） */
    names: [string, string, string]
    plane: FlatPlane
    /** 今の平面の位置と、その範囲（垂直な座標の設定の箱の範囲） */
    pos: number
    range: [number, number]
    /** 切り口か（投影なら平面のボタンだけ） */
    slice: boolean
    playing: boolean
    speed: number
    onPlane: (p: FlatPlane) => void
    onPos: (c: number) => void
    onPlay: () => void
    onSpeed: (s: number) => void
    onReset: () => void
  }
  let { names, plane, pos, range, slice, playing, speed, onPlane, onPos, onPlay, onSpeed, onReset }: Props = $props()

  const PLANES: FlatPlane[] = [2, 0, 1]
  /** 垂直な座標の名前（「z = 0.50」の z） */
  const normal = $derived(names[plane])
  /** 表示する数の桁: 範囲の 1/1000 ほど（数だけ丸める。位置そのものは丸めない） */
  const digits = $derived(Math.max(0, Math.min(6, Math.ceil(-Math.log10(Math.max(1e-9, (range[1] - range[0]) / 1000))))))
  const show = (v: number) => (Math.abs(v) < 1e-12 ? 0 : v).toFixed(digits)
  const nextSpeed = $derived(FLAT_SPEEDS[(FLAT_SPEEDS.indexOf(speed as (typeof FLAT_SPEEDS)[number]) + 1) % FLAT_SPEEDS.length])
</script>

<div class="flat-slice" role="group" aria-label="2D の断面">
  <div class="planes" role="radiogroup" aria-label="断面の平面">
    {#each PLANES as p (p)}
      <button role="radio" aria-checked={plane === p} class:selected={plane === p}
        title="{planeName(names, p)} 平面（{names[p]} = 一定）で{slice ? '切る' : '見る'}"
        onclick={() => onPlane(p)}>{planeName(names, p)}</button>
    {/each}
  </div>
  {#if slice}
    <div class="pos">
      <span class="value">
        <EditableValue value={pos} prefix="{normal} = " chars={Math.max(4, show(pos).length)} format={show} label="断面の位置 {normal}" onChange={onPos} />
      </span>
      <input
        type="range"
        min={range[0]}
        max={range[1]}
        step="any"
        value={pos}
        aria-label="断面の位置 {normal}"
        oninput={(e) => onPos(e.currentTarget.valueAsNumber)}
      />
      <button class="mini" class:on={playing} onclick={onPlay}
        aria-label="断面の位置を{playing ? '止める' : '自動で動かす'}"
        title={playing ? '止める' : `位置を自動で動かす（最小 → 最大 → 最小の往復。片道 ${FLAT_PLAY_SECONDS / speed} 秒）`}>{playing ? '❚❚' : '▶'}</button>
      <button class="mini speed" onclick={() => onSpeed(nextSpeed)}
        aria-label="再生の速さ（今 {speed} 倍）" title="再生の速さ（押すと {nextSpeed} 倍）">{speed}×</button>
      <button class="mini" disabled={pos === 0 && !playing} onclick={onReset}
        aria-label="断面の位置を 0 に戻す" title="0 に戻す（再生も止める）">⟲</button>
    </div>
  {/if}
</div>

<style>
  .flat-slice {
    position: fixed;
    top: 100px;
    right: 12px;
    z-index: 5;
    display: flex;
    flex-direction: column;
    align-items: flex-end;
    gap: 6px;
  }
  .planes {
    display: flex;
    border: 1px solid var(--border-strong);
    border-radius: 8px;
    overflow: hidden;
    background: var(--panel);
  }
  .planes button {
    padding: 6px 10px;
    border: none;
    background: none;
    color: var(--muted);
    font-size: 13px;
    font-weight: 600;
    font-style: italic;
    cursor: pointer;
  }
  .planes button.selected {
    background: var(--hover);
    color: var(--text);
  }
  .pos {
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 4px 8px;
    border: 1px solid var(--border-strong);
    border-radius: 8px;
    background: var(--panel);
  }
  .pos input[type='range'] {
    width: 180px;
  }
  .value {
    font: 12px var(--mono);
    color: var(--text);
  }
  .mini {
    min-width: 24px;
    height: 22px;
    padding: 0 3px;
    border: 1px solid var(--border-strong);
    border-radius: 5px;
    background: var(--bg);
    color: var(--muted);
    font-size: 10px;
    cursor: pointer;
  }
  .mini.speed {
    min-width: 30px;
  }
  .mini.on {
    background: #2d70b3;
    border-color: #2d70b3;
    color: #fff;
  }
  .mini:disabled {
    opacity: 0.35;
    cursor: default;
  }
</style>
