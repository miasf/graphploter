<script lang="ts">
  // 跳びの端の ○●の ⚙ の項目（文書 25 の FV20）: 跳びの端に ○ と ● を描く。計算エンジンの側は `core/src/holes.rs` の `jumps`
  // 値は item.view に入れる（onView({ 鍵: 値 })。計算エンジンには「鍵=値」の行で届く）。出す行は features.ts が決める
  // 既定は jumpEnds.json の true・false（計算エンジンも同じファイルを読む。ここだけ書き換えれば両方が変わる）
  import initial from './jumpEnds.json'
  import type { ViewPanelProps } from './panels'

  let { item, onView }: ViewPanelProps = $props()

  const shown = $derived(item.view?.jumps === undefined ? initial : item.view.jumps === true)
</script>

<label class="check">
  <input type="checkbox" checked={shown} onchange={(e) => onView({ jumps: e.currentTarget.checked === initial ? undefined : e.currentTarget.checked })} />
  跳びの端に ○ と ● を描く（● は値を含む端）
</label>
