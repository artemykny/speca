import { defineConfig } from 'vite'
import { feedbackStore } from './changes/store.js'

function feedback(server) {
  server.middlewares.use(feedbackStore())
}

export default defineConfig({
  plugins: [{ name: 'local-review', configureServer: feedback, configurePreviewServer: feedback }],
  preview: { host: '127.0.0.1' },
  optimizeDeps: {
    include: ['react', 'react/jsx-dev-runtime', 'react-dom/client', 'lucide-react', 'markdown-it', 'diff'],
  },
  server: {
    host: '127.0.0.1',
    port: 4177,
    strictPort: true,
    fs: { allow: ['.', '../../docs/changes.md', '../../docs/specification', '../../docs/product'] },
  },
})
