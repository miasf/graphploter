<script lang="ts">
  // 格子の絵と表の ⚙ の項目（文書 25 の FV5）: 並べ方（表・らせん・幅 w）・始まりを 0 にする・数を書く
  // 値は item.view に入れる（onView({ 鍵: 値 })。計算エンジンには「鍵=値」の行で届く）。出す行は features.ts が決める
  import type { ViewPanelProps } from './panels'

  let {}: ViewPanelProps = $props()
</script>
