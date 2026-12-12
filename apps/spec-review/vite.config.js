import { defineConfig } from 'vite'

export default defineConfig({
  optimizeDeps: {
    include: ['react', 'react/jsx-dev-runtime', 'react-dom/client', 'lucide-react', 'markdown-it'],
  },
  server: {
    host: '127.0.0.1',
    port: 4177,
    strictPort: true,
    fs: { allow: ['.', '../../docs/specification', '../../docs/product'] },
  },
})
