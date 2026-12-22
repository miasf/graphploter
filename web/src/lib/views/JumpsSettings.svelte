<script lang="ts">
  // 跳びの端の ○●の ⚙ の項目（文書 25 の FV20）: 跳びの端に ○ と ● を描く。計算エンジンの側は `core/src/holes.rs` が `crate::views::settings()` で読む
  // 値は item.view に入れる（onView({ 鍵: 値 })。計算エンジンには「鍵=値」の行で届く）。出す行は features.ts が決める
  import type { ViewPanelProps } from './panels'

  let {}: ViewPanelProps = $props()
</script>
