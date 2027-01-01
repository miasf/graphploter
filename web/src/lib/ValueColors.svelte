<script lang="ts">
  // 値の色の帯と、その設定。色で値を表す図は、どの行でもこの 1 つを使う（帯を押すと、すぐ下に設定が開く。帯の位置は動かない）
  import { playOnce } from './playWords'
  import EditableValue from './EditableValue.svelte'
  import PaletteStrip from './PaletteStrip.svelte'
  import ValueBar from './ValueBar.svelte'
  import { BANDS_DEFAULT, BANDS_MAX, BANDS_MIN } from './bands'
  import { isDiverging, type ValueColors } from './valueRamp'
  import type { DrawnScale } from './valueScale'
  import type { PaletteSpec } from './types'

  interface Props {
    name?: string
    /** 図が実際に使っている範囲と色（Viewer が知らせる）。まだ無ければ null（場所だけ取る） */
    scale: DrawnScale | null
    /** 式の色 */
    base: string
    at?: number | null
    colors?: ValueColors
    onColors: (c: ValueColors | undefined) => void
    /** 色の範囲を手で決める（無ければ自動だけ） */
    onRange?: (r: [number, number] | undefined) => void
    /** 手で決めた範囲か */
    ownRange?: boolean
    /** 範囲の欄に式を書くための props（文書 20 の PF0） */
    fieldProps?: (side: 0 | 1) => object
    bands?: number
    onBands?: (n: number | undefined) => void
    /** 面を平面へつぶす（1 で元の高さ、0 で平面の塗り分け）。使えない図では無し */
    lift?: { value: number; playing: boolean; set: (v: number) => void; flip: () => void; play: () => void }
    /** 切り口の深さ（0 で開かない、1 で向こうの端まで）。切り欠きの図だけ */
    cut?: { value: number; home: number; set: (v: number) => void }
    log?: boolean
    onLog?: (on: boolean) => void
  }
  let { name, scale, base, at = null, colors, onColors, onRange, ownRange = false, fieldProps, bands, onBands, lift, cut, log = false, onLog }: Props = $props()
  let open = $state(false)
  const full = $derived(scale ? { ...scale, base } : null)
  const num = (v: number) => (Math.abs(v) < 1e-12 ? '0' : String(Number(v.toPrecision(4))))
  function choose(palette: PaletteSpec) {
    const next: ValueColors = { ...colors, palette }
    // 正負の配色は、0 を真ん中に置いて読むもの（別の種類に替えたら外す。自分で決めた入り切りは、同じ種類の間は残す）
    const [was, is] = [!!colors && isDiverging(colors), isDiverging(next)]
    if (was !== is) next.zero = is || undefined
    onColors(next)
  }
</script>

<!-- 色の無い見せ方の間も、行の高さは同じ -->
<div class="top" class:blank={!scale}>
<button type="button" class="open" aria-expanded={open} aria-label="値の色の設定" title="押すと、色・範囲・段を選べます" onmousedown={(e) => e.preventDefault()} onclick={() => (open = !open)}>
  <ValueBar {name} scale={full} {at} />
</button>
{#if lift}
  <button type="button" class="flat" aria-pressed={lift.value < 0.5} title={lift.value < 0.5 ? '元の高さに戻す' : '色を付けたまま、面を平面へ射影する'} onmousedown={(e) => e.preventDefault()} onclick={lift.flip}>平面へ</button>
{/if}
{#if cut}
  <input class="depth" type="range" min="0" max="0.98" step="0.01" value={cut.value} title="切り口の深さ" aria-label="切り口の深さ（0 で開かない）" oninput={(e) => cut.set(e.currentTarget.valueAsNumber)} ondblclick={() => cut.set(cut.home)} />
{/if}
</div>
{#if open && scale}
  <div class="panel">
    <PaletteStrip value={colors?.palette ?? ''} label="値の色の配色" grouped onChange={choose} />
    <div class="row">
      <button type="button" class="chip" aria-pressed={!colors} title="この図の、はじめの色に戻す" onclick={() => onColors(undefined)}>はじめの色</button>
      <button type="button" class="chip" disabled={!colors} aria-pressed={!!colors?.reverse} onclick={() => colors && onColors({ ...colors, reverse: !colors.reverse || undefined })}>逆順</button>
      <button type="button" class="chip" disabled={!colors} aria-pressed={!!colors?.zero} title="色の範囲を −q 〜 q にそろえる" onclick={() => colors && onColors({ ...colors, zero: !colors.zero || undefined })}>0 を真ん中に</button>
      {#if onLog}<button type="button" class="chip" aria-pressed={log} title="値の差が何桁もあるとき、小さな値の違いも色で見分けられる" onclick={() => onLog(!log)}>対数</button>{/if}
    </div>
    {#if onBands}
      <div class="row">
        <button type="button" class="chip" aria-pressed={!bands} onclick={() => onBands(undefined)}>なめらか</button>
        <button type="button" class="chip" aria-pressed={!!bands} title="きりの良い値で区切る（0 は必ず境）" onclick={() => onBands(bands ?? BANDS_DEFAULT)}>段で区切る</button>
        <!-- 段の数はいつも出しておく（押しても並びが変わらない） -->
        <input type="range" min={BANDS_MIN} max={BANDS_MAX} step="1" value={bands ?? BANDS_DEFAULT} disabled={!bands} aria-label="およその段の数" oninput={(e) => onBands(e.currentTarget.valueAsNumber)} />
        <span class="count">約 {bands ?? BANDS_DEFAULT}</span>
      </div>
    {/if}
    {#if lift}
      <div class="row">
        <span>高さ</span>
        <input type="range" min="0" max="1" step="0.005" value={lift.value} aria-label="面の高さ（0 で平面、1 で元の曲面）" oninput={(e) => lift.set(e.currentTarget.valueAsNumber)} />
        <span class="count">{lift.value.toFixed(2)}</span>
        <button type="button" class="chip" aria-label={lift.playing ? '止める' : '平面から曲面へ動かす'} title={playOnce(lift.playing, '0（平面）', '1（曲面）', 4)} onclick={lift.play}>{lift.playing ? '❚❚' : '▶'}</button>
      </div>
    {/if}
    {#if onRange && scale}
      {@const r = scale.range}
      <div class="row" role="group" aria-label="色の範囲">
        <span>範囲</span>
        <EditableValue chars={7} value={r[0]} label="色の範囲の最小" format={num} onChange={(v) => v < r[1] && onRange([v, r[1]])} {...fieldProps?.(0)} />
        <span>〜</span>
        <EditableValue chars={7} value={r[1]} label="色の範囲の最大" format={num} onChange={(v) => v > r[0] && onRange([r[0], v])} {...fieldProps?.(1)} />
        <button type="button" class="chip" aria-pressed={!ownRange} title="図の値から自動で決める" onclick={() => onRange(undefined)}>自動</button>
      </div>
    {/if}
  </div>
{/if}

<style>
  .top {
    display: flex;
    align-items: end;
    gap: 6px;
  }
  .blank {
    visibility: hidden;
  }
  .depth {
    flex: 0 0 76px;
    min-width: 0;
    height: 18px;
    margin: 0;
  }
  .flat {
    flex: 0 0 auto;
    height: 18px;
    padding: 0 6px;
    border: 1px solid var(--border-strong);
    border-radius: 4px;
    background: var(--panel);
    color: var(--text);
    font-size: 11px;
    line-height: 15px;
    cursor: pointer;
  }
  .flat[aria-pressed='true'] {
    border-color: var(--accent, #2d70b3);
    background: var(--accent, #2d70b3);
    color: #fff;
  }
  .open {
    display: block;
    flex: 1 1 0;
    min-width: 0;
    padding: 0;
    border: 0;
    background: none;
    color: inherit;
    font: inherit;
    text-align: left;
    cursor: pointer;
  }
  .panel {
    display: grid;
    gap: 6px;
    margin-top: 6px;
    padding: 8px;
    border: 1px solid var(--border-strong);
    border-radius: 6px;
    font-size: 12px;
  }
  .row {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px;
    min-height: 26px;
  }
  .row input {
    flex: 1 1 60px;
    min-width: 0;
  }
  .chip {
    height: 24px;
    padding: 0 8px;
    border: 1px solid var(--border-strong);
    border-radius: 6px;
    background: var(--panel);
    color: var(--text);
    font-size: 12px;
    cursor: pointer;
  }
  .chip[aria-pressed='true'] {
    border-color: var(--accent, #2d70b3);
    background: var(--accent, #2d70b3);
    color: #fff;
  }
  .chip:disabled {
    opacity: 0.45;
    cursor: default;
  }
  .count {
    font-variant-numeric: tabular-nums;
  }
  @media (pointer: coarse) {
    .chip {
      height: 36px;
    }
  }
</style>
