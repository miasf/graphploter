<script lang="ts">
  // 劣微分 ∂f(a) の図の ⚙ の項目（文書 41 の CG7）: 描く直線（2 変数なら平面）の傾き。図の上の点をつかんでも変わる
  // 値は item.view に入れる（onView({ 鍵: 値 })。計算エンジンには「鍵=値」の行で届く）。鍵は core/src/views/support.rs と同じ。
  // 2 つ目の項目は、1 変数の行でも消さずに薄くする（式を直しても、項目の位置が動かない。docs/ui-layout.md）
  import EditableValue from '../EditableValue.svelte'
  import type { ViewPanelProps } from './panels'
  import { supportSlope } from './supportRow.ts'

  let { item, onView, field }: ViewPanelProps = $props()

  const now = $derived(supportSlope(item.view, item.scene))
</script>

<label class="row">
  <input type="checkbox" checked={item.view?.prop !== false} onchange={(e) => onView({ prop: e.currentTarget.checked ? undefined : false })} />
  支える直線（2 変数なら平面）を描く
</label>
<div class="row">
  <span class="name">{now.plane ? 'x 方向の傾き' : '直線の傾き s'}</span>
  <EditableValue chars={7} value={now.slope[0]} label="支える直線（平面）の傾き" onChange={(v) => onView({ slope: v })} {...field('view.slope')} />
</div>
<div class="row" class:off={!now.plane}>
  <span class="name">y 方向の傾き</span>
  <EditableValue chars={7} value={now.slope[1]} label="支える平面の y 方向の傾き（2 変数の関数だけ）" onChange={(v) => onView({ slope2: v })} {...field('view.slope2')} />
</div>

<style>
  .row {
    display: flex;
    align-items: center;
    gap: 8px;
    min-height: 32px;
    font-size: 13px;
  }

  .name {
    flex: 0 0 8em;
  }

  .off {
    opacity: 0.5;
  }
</style>
