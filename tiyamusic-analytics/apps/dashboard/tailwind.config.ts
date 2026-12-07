import type { Config } from 'tailwindcss';

export default {
  content: ['./index.html', './src/**/*.{ts,tsx}'],
  darkMode: 'class',
  theme: {
    extend: {
      fontFamily: {
        sans: ['Inter', 'system-ui', '-apple-system', 'sans-serif'],
      },
      colors: {
        surface: {
          950: '#09090b',
          900: '#0f1014',
          850: '#16181f',
          800: '#1c1f28',
        },
        accent: {
          500: '#ff5c7c',
          600: '#e84366',
        },
      },
    },
  },
  plugins: [],
} satisfies Config;
