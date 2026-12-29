import { defineConfig } from 'vitepress'

const repo = 'https://github.com/Vincent-the-gamer/Nyx'

export default defineConfig({
  title: 'Nyx',
  description: 'A native desktop GUI for oh-my-pi (omp).',
  appearance: 'force-dark',
  cleanUrls: true,
  head: [
    ['link', { rel: 'icon', type: 'image/svg+xml', href: '/logo.svg' }],
    ['meta', { name: 'theme-color', content: '#05050a' }],
    ['meta', { property: 'og:type', content: 'website' }],
    ['meta', { property: 'og:site_name', content: 'Nyx' }],
  ],
  locales: {
    root: {
      label: 'English',
      lang: 'en',
      title: 'Nyx',
      description: 'A native desktop GUI for oh-my-pi (omp).',
      themeConfig: {
        nav: [
          { text: 'Guide', link: '/guide/' },
          { text: 'Reference', link: '/reference/omp-compatibility' },
          { text: 'Development', link: '/development/' },
          { text: 'Releases', link: `${repo}/releases` },
        ],
        sidebar: {
          '/guide/': [
            {
              text: 'Guide',
              items: [
                { text: 'Overview', link: '/guide/' },
                { text: 'Getting started', link: '/guide/getting-started' },
                { text: 'Chat & composer', link: '/guide/chat' },
                { text: 'Sessions & workers', link: '/guide/sessions' },
                { text: 'Models & providers', link: '/guide/models' },
                { text: 'Usage & costs', link: '/guide/usage' },
                { text: 'Integrations', link: '/guide/integrations' },
                { text: 'Settings & config files', link: '/guide/settings' },
              ],
            },
          ],
          '/reference/': [
            {
              text: 'Reference',
              items: [
                { text: 'omp compatibility', link: '/reference/omp-compatibility' },
                { text: 'Keyboard shortcuts', link: '/reference/shortcuts' },
                { text: 'Command line', link: '/reference/cli' },
                { text: 'Data & storage', link: '/reference/data-paths' },
                { text: 'Limitations & troubleshooting', link: '/reference/troubleshooting' },
              ],
            },
          ],
          '/development/': [
            {
              text: 'Development',
              items: [{ text: 'Build from source', link: '/development/' }],
            },
          ],
        },
        outline: { level: [2, 3], label: 'On this page' },
        docFooter: { prev: 'Previous page', next: 'Next page' },
        editLink: {
          pattern: `${repo}/edit/main/docs/:path`,
          text: 'Edit this page on GitHub',
        },
      },
    },
    zh: {
      label: '简体中文',
      lang: 'zh-CN',
      title: 'Nyx',
      description: 'oh-my-pi（omp）的原生桌面 GUI。',
      themeConfig: {
        nav: [
          { text: '指南', link: '/zh/guide/' },
          { text: '参考', link: '/zh/reference/omp-compatibility' },
          { text: '开发', link: '/zh/development/' },
          { text: '发布', link: `${repo}/releases` },
        ],
        sidebar: {
          '/zh/guide/': [
            {
              text: '指南',
              items: [
                { text: '概览', link: '/zh/guide/' },
                { text: '快速开始', link: '/zh/guide/getting-started' },
                { text: '对话与输入框', link: '/zh/guide/chat' },
                { text: '会话与 Worker', link: '/zh/guide/sessions' },
                { text: '模型与服务商', link: '/zh/guide/models' },
                { text: '用量与费用', link: '/zh/guide/usage' },
                { text: '集成与扩展', link: '/zh/guide/integrations' },
                { text: '设置与配置文件', link: '/zh/guide/settings' },
              ],
            },
          ],
          '/zh/reference/': [
            {
              text: '参考',
              items: [
                { text: 'omp 兼容性', link: '/zh/reference/omp-compatibility' },
                { text: '键盘快捷键', link: '/zh/reference/shortcuts' },
                { text: '命令行', link: '/zh/reference/cli' },
                { text: '数据与存储', link: '/zh/reference/data-paths' },
                { text: '限制与故障排查', link: '/zh/reference/troubleshooting' },
              ],
            },
          ],
          '/zh/development/': [
            {
              text: '开发',
              items: [{ text: '从源码构建', link: '/zh/development/' }],
            },
          ],
        },
        outline: { level: [2, 3], label: '本页目录' },
        docFooter: { prev: '上一页', next: '下一页' },
        editLink: {
          pattern: `${repo}/edit/main/docs/:path`,
          text: '在 GitHub 上编辑此页',
        },
        footer: {
          message: '基于 MIT 许可证发布。',
          copyright: '为 oh-my-pi 而构建。',
        },
      },
    },
  },
  themeConfig: {
    logo: { src: '/logo.svg', width: 28, height: 28 },
    siteTitle: 'Nyx',
    socialLinks: [{ icon: 'github', link: repo }],
    search: {
      provider: 'local',
      options: {
        locales: {
          root: {
            translations: {
              button: { buttonText: 'Search docs', buttonAriaLabel: 'Search docs' },
              modal: {
                displayDetails: 'Display detailed list',
                resetButtonTitle: 'Reset search',
                backButtonTitle: 'Close search',
                noResultsText: 'No results for',
                footer: {
                  selectText: 'to select',
                  navigateText: 'to navigate',
                  closeText: 'to close',
                },
              },
            },
          },
          zh: {
            translations: {
              button: { buttonText: '搜索文档', buttonAriaLabel: '搜索文档' },
              modal: {
                displayDetails: '显示详细列表',
                resetButtonTitle: '重置搜索',
                backButtonTitle: '关闭搜索',
                noResultsText: '未找到结果：',
                footer: {
                  selectText: '选择',
                  navigateText: '切换',
                  closeText: '关闭',
                },
              },
            },
          },
        },
      },
    },
    footer: {
      message: 'Released under the MIT License.',
      copyright: 'Built for oh-my-pi.',
    },
  },
  markdown: {
    theme: 'vitesse-dark',
  },
})
