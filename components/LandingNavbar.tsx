'use client';

import { motion } from 'framer-motion';

const links = [
  { label: 'Features', href: '#features' },
  { label: 'Verification Tools', href: '#tools' },
  { label: 'Analytics', href: '#analytics' },
  { label: 'FAQ', href: '#faq' },
];

export default function LandingNavbar() {
  return (
    <motion.header
      initial={{ y: -32, opacity: 0 }}
      animate={{ y: 0, opacity: 1 }}
      transition={{ duration: 0.5, ease: 'easeOut' }}
      className="sticky top-0 z-50 mx-auto w-full border-b border-white/5 bg-slate-950/80 backdrop-blur-xl"
    >
      <div className="mx-auto flex max-w-7xl items-center justify-between px-6 py-4 sm:px-8 lg:px-10">
        <a href="#home" className="text-xl font-semibold tracking-tight text-white">
          RustGuard
        </a>
        <nav className="hidden items-center gap-8 md:flex">
          {links.map((link) => (
            <a key={link.href} href={link.href} className="text-sm text-slate-300 transition hover:text-white">
              {link.label}
            </a>
          ))}
        </nav>
        <div className="flex items-center gap-3">
          <a
            href="/dashboard"
            className="inline-flex items-center justify-center rounded-full bg-gradient-to-r from-cyan-400 to-indigo-500 px-5 py-2.5 text-sm font-medium text-slate-950 shadow-glow transition hover:shadow-glow/80"
          >
            Launch Tool
          </a>
        </div>
      </div>
    </motion.header>
  );
}
