import DefaultTheme from 'vitepress/theme'
import '@fontsource-variable/space-grotesk'
import '@fontsource-variable/noto-sans-sc'
import Layout from './Layout.vue'
import './custom.css'

export default {
  ...DefaultTheme,
  Layout,
}
