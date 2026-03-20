import { defineConfig } from 'vite'
import react from '@vitejs/plugin-react'

// https://vite.dev/config/
export default defineConfig({
  plugins: [react()],
  server: {
    proxy: {
      // Proxy WebSocket connections to the Rust backend
      '/ws': {
        target: 'http://localhost:3001',
        ws: true,
      },
      // Proxy API calls to the Rust backend
      '/health': {
        target: 'http://localhost:3001',
      },
    },
  },
})
