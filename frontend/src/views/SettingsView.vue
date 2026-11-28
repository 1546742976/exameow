<script setup lang="ts">
import { useRouter } from 'vue-router'
import { useI18nStore } from '@/stores/i18n'
import { SUPPORTED_LOCALES } from '@/i18n/locales'
import { useTheme, type Theme, type AccentColor } from '@/composables/useTheme'
import LocalTransfer from '@/components/settings/LocalTransfer.vue'
import { isTauri } from '@/utils/platform'
import BaseSelect from '@/components/common/BaseSelect.vue'
import {
  ArrowLeftIcon,
  LanguageIcon,
  SunIcon,
  CheckIcon,
  SwatchIcon,
  SparklesIcon,
} from '@heroicons/vue/24/outline'

const router = useRouter()
const i18n = useI18nStore()
const { theme, accent, setTheme, setAccent } = useTheme()

const themeOptions: { value: Theme; key: 'themeSystem' | 'themeLight' | 'themeDark' }[] = [
  { value: 'system', key: 'themeSystem' },
  { value: 'light', key: 'themeLight' },
  { value: 'dark', key: 'themeDark' },
]

const accentOptions: {
  value: AccentColor
  key: 'accentBlue' | 'accentGreen' | 'accentCoral' | 'accentPurple' | 'accentAmber'
  primary: string
  container: string
}[] = [
  { value: 'blue', key: 'accentBlue', primary: '#266CFF', container: '#DBE1FF' },
  { value: 'green', key: 'accentGreen', primary: '#2E7D4F', container: '#C6F6D5' },
  { value: 'coral', key: 'accentCoral', primary: '#E05642', container: '#FFDBD6' },
  { value: 'purple', key: 'accentPurple', primary: '#8A49E2', container: '#EDDDFF' },
  { value: 'amber', key: 'accentAmber', primary: '#BD8900', container: '#FFDF96' },
]

</script>

<template>
  <div>
    <div class="flex items-center gap-2 mb-6">
      <button class="btn-icon" @click="router.push('/mine')">
        <ArrowLeftIcon class="w-5 h-5 rtl:rotate-180" />
      </button>
      <h1 class="text-display-sm">{{ i18n.t('settingsTitle') }}</h1>
    </div>
    <LocalTransfer v-if="isTauri()" />

    <!-- Language -->
    <div class="card-filled p-5 mb-4">
      <label class="text-label-md flex items-center justify-center gap-1.5 mb-4" style="color: rgb(var(--md-on-surface-variant))">
        <LanguageIcon class="w-4 h-4" />
        {{ i18n.t('settingsLanguage') }}
      </label>
      <div class="max-w-[280px] mx-auto">
        <BaseSelect
          :model-value="i18n.locale"
          :options="SUPPORTED_LOCALES.map(l => ({ value: l.code, label: l.nativeName }))"
          @update:model-value="i18n.setLocale($event)"
        />
      </div>
    </div>

    <!-- Theme Mode & Pixel Accent Palette -->
    <div class="card-filled p-5 sm:p-6 mb-4">
      <div class="flex items-center justify-between gap-4 mb-5">
        <label class="text-label-md font-semibold flex items-center gap-2" style="color: rgb(var(--md-on-surface-variant))">
          <SunIcon class="w-4 h-4" />
          {{ i18n.t('settingsTheme') }}
        </label>
        <div class="w-[160px]">
          <BaseSelect
            :model-value="theme"
            :options="themeOptions.map(o => ({ value: o.value, label: i18n.t(o.key) }))"
            @update:model-value="setTheme($event)"
          />
        </div>
      </div>

      <div class="divider my-5" />

      <!-- Material You Dynamic Accent Palette Picker -->
      <div>
        <label class="text-label-sm font-bold flex items-center gap-2 mb-4" style="color: rgb(var(--md-on-surface))">
          <SwatchIcon class="w-5 h-5 shrink-0" style="color: rgb(var(--md-primary))" />
          {{ i18n.t('settingsAccentColor') }}
        </label>

        <!-- Pixel Live UI Preview Widget -->
        <div class="p-4 sm:p-5 rounded-[28px] border border-[rgb(var(--md-outline-variant)/0.3)] bg-[rgb(var(--md-surface-container))] mb-5 overflow-hidden transition-all duration-300 shadow-inner">
          <div class="text-[11px] font-bold uppercase tracking-widest mb-3 text-center" style="color: rgb(var(--md-on-surface-variant))">
            ✨ Material You Live Preview
          </div>
          <div class="flex flex-wrap items-center justify-center gap-3">
            <button class="btn-filled !h-9 text-xs !px-4 gap-1.5 shadow-sm pointer-events-none">
              <SparklesIcon class="w-4 h-4" />
              <span>Exameow AI</span>
            </button>
            <div class="chip-filter chip-filter-active !h-9 !px-3.5 text-xs font-semibold !rounded-full pointer-events-none shadow-xs">
              <span>{{ i18n.t('typeSingle') }}</span>
            </div>
            <span
              class="inline-flex items-center px-3.5 h-7 rounded-full text-xs font-bold pointer-events-none"
              :style="{ backgroundColor: 'rgb(var(--md-primary-container))', color: 'rgb(var(--md-on-primary-container))' }"
            >
              {{ i18n.t('diffMedium') }}
            </span>
          </div>
        </div>

        <!-- 5 Dual-Tone Material You Color Wheels -->
        <div class="grid grid-cols-5 gap-1.5 sm:gap-3">
          <button
            v-for="a in accentOptions"
            :key="a.value"
            class="group relative flex flex-col items-center justify-center gap-1.5 p-2 sm:p-3.5 rounded-2xl sm:rounded-[24px] border transition-all duration-300 ease-[cubic-bezier(0.34,1.56,0.64,1)] active:scale-95 cursor-pointer"
            :style="{
              backgroundColor: accent === a.value ? 'rgb(var(--md-surface-container-highest))' : 'rgb(var(--md-surface-container-low))',
              borderColor: accent === a.value ? 'rgb(var(--md-primary))' : 'rgb(var(--md-outline-variant)/0.3)',
              boxShadow: accent === a.value ? '0 4px 16px rgba(var(--md-primary) / 0.18)' : 'none',
            }"
            :title="i18n.t(a.key)"
            @click="setAccent(a.value)"
          >
            <!-- Dual-Tone Concentric Circle Swatch -->
            <div
              class="w-9 h-9 sm:w-12 sm:h-12 rounded-full relative flex items-center justify-center transition-transform duration-300 group-hover:scale-105 shadow-md overflow-hidden shrink-0"
              :style="{ backgroundColor: a.primary }"
            >
              <div
                class="w-4 h-4 sm:w-6 sm:h-6 rounded-full flex items-center justify-center shadow-xs"
                :style="{ backgroundColor: a.container }"
              >
                <CheckIcon v-if="accent === a.value" class="w-3 h-3 sm:w-4 sm:h-4 text-black stroke-[3]" />
              </div>
            </div>

            <!-- Hide text label on mobile, show on sm desktop screens -->
            <span
              class="hidden sm:block text-xs font-bold tracking-tight truncate w-full text-center"
              :style="{ color: accent === a.value ? 'rgb(var(--md-primary))' : 'rgb(var(--md-on-surface-variant))' }"
            >
              {{ i18n.t(a.key) }}
            </span>
          </button>
        </div>
      </div>
    </div>

  </div>
</template>
