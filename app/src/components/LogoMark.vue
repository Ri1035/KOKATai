<script setup lang="ts">
// KOKATai brand mark: the cat-and-hourglass illustration from design/logo/mark.svg.
// mark-paused.svg is the pre-desaturated copy used while tracking is paused.
// One master drawing is scaled to every UI size; the app icon, favicon and extension icons
// are rendered from the same artwork.
import { computed } from "vue";
import raw from "../../design/logo/mark.svg?raw";
import rawPaused from "../../design/logo/mark-paused.svg?raw";

const props = withDefaults(defineProps<{ size?: number; paused?: boolean }>(), { size: 24, paused: false });

const html = computed(() =>
  (props.paused ? rawPaused : raw)
    .replace(/<!--[\s\S]*?-->/g, "")
    .replace(/<title>[\s\S]*?<\/title>/, "")
    .replace("<svg ", `<svg width="${props.size}" height="${props.size}" aria-hidden="true" `),
);
</script>

<template>
  <span class="logo-mark" :style="{ width: size + 'px', height: size + 'px' }" v-html="html" />
</template>

<style scoped>
.logo-mark {
  display: block;
  flex: none;
  line-height: 0;
}
.logo-mark :deep(svg) {
  display: block;
}
</style>
