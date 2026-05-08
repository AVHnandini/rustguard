import type { Config } from 'tailwindcss';

const config: Config = {
  content: ['./app/**/*.{js,ts,jsx,tsx}', './components/**/*.{js,ts,jsx,tsx}'],
  theme: {
    extend: {
      colors: {
        surface: '#070b18',
        panel: '#0f162e',
        border: '#1f2a4a',
        glow: '#7c3aed',
      },
      boxShadow: {
        glow: '0 25px 80px rgba(124, 58, 237, 0.18)',
        soft: '0 18px 60px rgba(15, 22, 46, 0.35)',
      },
      backgroundImage: {
        'radial-glow': 'radial-gradient(circle at top left, rgba(99, 102, 241, 0.2), transparent 36%), radial-gradient(circle at bottom right, rgba(6, 182, 212, 0.15), transparent 28%)',
      },
    },
  },
  plugins: [],
};

export default config;
