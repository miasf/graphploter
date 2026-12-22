<script lang="ts">
  // データの点の ⚙ の項目（文書 25 の FV2）: 残差の線・値の行・当てはめの初めの値
  // 値は item.view に入れる（onView({ 鍵: 値 })。計算エンジンには「鍵=値」の行で届く）。出す行は features.ts が決める
  import type { ViewPanelProps } from './panels'

  let {}: ViewPanelProps = $props()
</script>
