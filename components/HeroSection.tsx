'use client';

import { motion } from 'framer-motion';
import { ArrowRight, Play, Sparkles } from 'lucide-react';

export default function HeroSection() {
  return (
    <section id="home" className="relative overflow-hidden rounded-3xl border border-white/10 bg-gradient-to-br from-slate-950/90 via-slate-900/80 to-slate-950/96 p-10 shadow-soft sm:p-14">
      <div className="absolute inset-x-0 top-0 h-72 bg-[radial-gradient(circle_at_top,_rgba(99,102,241,0.18),_transparent_42%)] opacity-80" />
      <div className="absolute inset-y-0 right-20 w-96 rounded-full bg-cyan-500/10 blur-3xl" />
      <div className="absolute left-10 top-24 h-36 w-36 rounded-full bg-purple-500/10 blur-3xl" />
      <div className="relative mx-auto flex max-w-6xl flex-col gap-10 text-center">
        <motion.div
          initial={{ opacity: 0, y: 18 }}
          animate={{ opacity: 1, y: 0 }}
          transition={{ duration: 0.65, ease: 'easeOut' }}
          className="inline-flex items-center justify-center gap-2 rounded-full border border-white/10 bg-white/5 px-4 py-2 text-sm text-cyan-200 shadow-glow"
        >
          <Sparkles className="h-4 w-4" />
          Premium Rust verification designed for teams and security-first engineers.
        </motion.div>
        <motion.div
          initial={{ opacity: 0, y: 24 }}
          animate={{ opacity: 1, y: 0 }}
          transition={{ delay: 0.1, duration: 0.7, ease: 'easeOut' }}
          className="space-y-6"
        >
          <h1 className="text-4xl font-semibold tracking-tight text-white sm:text-5xl lg:text-6xl">
            Rust Verification & Bounded Model Checking Platform
          </h1>
          <p className="mx-auto max-w-3xl text-lg leading-8 text-slate-300 sm:text-xl">
            Upload Rust programs, verify assertions, analyze branches, detect panics, and visualize verification analytics.
          </p>
          <div className="mx-auto flex flex-col items-center justify-center gap-4 sm:flex-row">
            <a
              href="/dashboard"
              className="inline-flex items-center justify-center rounded-full bg-gradient-to-r from-indigo-500 via-violet-500 to-cyan-400 px-6 py-3 text-sm font-semibold text-slate-950 shadow-glow transition hover:scale-[1.02]"
            >
              Start Verification
            </a>
            <a
              href="#tools"
              className="inline-flex items-center justify-center rounded-full border border-white/10 bg-slate-900/90 px-6 py-3 text-sm font-semibold text-white transition hover:bg-slate-800"
            >
              View Demo
              <ArrowRight className="ml-2 h-4 w-4" />
            </a>
          </div>
        </motion.div>
      </div>
    </section>
  );
}
