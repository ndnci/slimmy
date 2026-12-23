import { defineConfig } from 'vitepress'

const guide = [
  {
    text: 'Introduction',
    items: [
      { text: 'What is Slimmy?', link: '/guide/introduction' },
      { text: 'Getting started', link: '/guide/getting-started' },
      { text: 'Platform support', link: '/guide/platforms' },
    ],
  },
  {
    text: 'Installation',
    items: [
      { text: 'Overview and editions', link: '/guide/installation' },
      { text: 'Linux', link: '/guide/install-linux' },
      { text: 'macOS', link: '/guide/install-macos' },
      { text: 'Windows', link: '/guide/install-windows' },
      { text: 'Updating', link: '/guide/updating' },
    ],
  },
  {
    text: 'Using Slimmy',
    items: [
      { text: 'Desktop application', link: '/guide/desktop' },
      { text: 'Projects', link: '/guide/projects' },
      { text: 'Automatic optimization', link: '/guide/automatic-optimization' },
      { text: 'The daemon', link: '/guide/daemon' },
      { text: 'Disk health', link: '/guide/disks' },
      { text: 'Headless servers', link: '/guide/headless' },
    ],
  },
  {
    text: 'How it saves space',
    items: [
      { text: 'Supported ecosystems', link: '/guide/ecosystems' },
      { text: 'Compression', link: '/guide/compression' },
      { text: 'Deduplication', link: '/guide/deduplication' },
      { text: 'Storage backends', link: '/guide/backends' },
    ],
  },
  {
    text: 'Docker',
    items: [
      { text: 'Docker', link: '/guide/docker' },
      { text: 'BuildKit', link: '/guide/buildkit' },
      { text: 'Coolify', link: '/guide/coolify' },
      { text: 'The Slimmy image', link: '/guide/docker-image' },
    ],
  },
  {
    text: 'When something goes wrong',
    items: [
      { text: 'Backup and recovery', link: '/guide/recovery' },
      { text: 'Troubleshooting', link: '/guide/troubleshooting' },
      { text: 'Uninstalling', link: '/guide/uninstall' },
      { text: 'FAQ', link: '/guide/faq' },
    ],
  },
]

const reference = [
  {
    text: 'Reference',
    items: [
      { text: 'Command line', link: '/reference/cli' },
      { text: 'Configuration', link: '/reference/configuration' },
      { text: 'Custom rules', link: '/reference/rules' },
      { text: 'Store format', link: '/reference/store-format' },
      { text: 'Local protocol', link: '/reference/protocol' },
    ],
  },
  {
    text: 'Security',
    items: [
      { text: 'Security', link: '/security/' },
      { text: 'Threat model', link: '/security/threat-model' },
    ],
  },
]

const project = [
  {
    text: 'Project',
    items: [
      { text: 'Architecture', link: '/architecture' },
      { text: 'Benchmarks', link: '/benchmarks/' },
      { text: 'Benchmark results', link: '/benchmarks/results' },
      { text: 'Decision records', link: '/adr/' },
      { text: 'Changelog', link: '/changelog' },
    ],
  },
  {
    text: 'Contributing',
    items: [
      { text: 'Contribution guide', link: '/contributing/' },
      { text: 'Developer guide', link: '/contributing/development' },
      { text: 'Translation guide', link: '/contributing/translation' },
    ],
  },
]

export default defineConfig({
  title: 'Slimmy',
  description: 'Free disk space taken by dependencies, builds and caches — automatically and safely.',
  lang: 'en',
  base: '/slimmy/',
  cleanUrls: true,
  lastUpdated: true,
  srcExclude: ['README.md'],
  head: [
    ['link', { rel: 'icon', type: 'image/svg+xml', href: '/slimmy/favicon.svg' }],
    ['meta', { name: 'theme-color', content: '#0B7A45' }],
  ],
  themeConfig: {
    logo: { light: '/mark.svg', dark: '/mark.svg', alt: 'Slimmy' },
    nav: [
      { text: 'Guide', link: '/guide/introduction', activeMatch: '/guide/' },
      { text: 'Reference', link: '/reference/cli', activeMatch: '/(reference|security)/' },
      { text: 'Benchmarks', link: '/benchmarks/' },
      { text: 'Architecture', link: '/architecture' },
      { text: 'Contributing', link: '/contributing/', activeMatch: '/contributing/' },
    ],
    sidebar: {
      '/guide/': guide,
      '/reference/': reference,
      '/security/': reference,
      '/benchmarks/': project,
      '/adr/': project,
      '/architecture': project,
      '/changelog': project,
      '/contributing/': project,
    },
    socialLinks: [{ icon: 'github', link: 'https://github.com/ndnci/slimmy' }],
    search: { provider: 'local' },
    editLink: {
      pattern: 'https://github.com/ndnci/slimmy/edit/main/docs/:path',
      text: 'Edit this page on GitHub',
    },
    footer: {
      message: 'Released under the MIT or Apache-2.0 licence.',
      copyright: 'Slimmy contributors',
    },
    outline: { level: [2, 3] },
  },
})
