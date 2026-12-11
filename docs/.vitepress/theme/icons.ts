import type { Component } from 'vue'
import {
  IconArrowBackUp, IconBrandDocker, IconBrandGithub, IconChartBar, IconCopy, IconDeviceDesktop, IconDownload, IconFileZip, IconFolders, IconRefresh,
  IconRocket, IconRuler2, IconSearch, IconServer2, IconSettings, IconShieldCheck, IconTerminal2,
} from '@tabler/icons-vue'

/** Tabler icons available to Markdown pages through `<Icon name="…" />` and the home feature cards. */
export const ICONS: Record<string, Component> = {
  undo: IconArrowBackUp, docker: IconBrandDocker, github: IconBrandGithub, chart: IconChartBar, dedup: IconCopy, desktop: IconDeviceDesktop,
  download: IconDownload, compress: IconFileZip, folders: IconFolders, update: IconRefresh, rocket: IconRocket, ruler: IconRuler2, search: IconSearch, server: IconServer2,
  settings: IconSettings, shield: IconShieldCheck, terminal: IconTerminal2,
}
