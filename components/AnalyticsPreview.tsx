'use client';

import { motion } from 'framer-motion';

const stats = [
  { label: 'Branch coverage', value: '92%', progress: 0.92, accent: 'from-cyan-400 to-indigo-500' },
  { label: 'Violations found', value: '4 issues', progress: 0.16, accent: 'from-violet-500 to-fuchsia-400' },
  { label: 'Assertions checked', value: '18 assertions', progress: 0.7, accent: 'from-sky-500 to-cyan-400' },
  { label: 'Runtime', value: '28 sec', progress: 0.55, accent: 'from-emerald-400 to-cyan-400' },
];

export default function AnalyticsPreview() {
  return (
    <section id="analytics" className="mt-20 rounded-3xl border border-white/10 bg-slate-950/95 p-8 shadow-soft">
      <div className="flex flex-col gap-4 xl:flex-row xl:items-end xl:justify-between">
        <div>
          <p className="text-sm uppercase tracking-[0.3em] text-cyan-300">Analytics snapshot</p>
          <h2 className="mt-3 text-3xl font-semibold text-white sm:text-4xl">Verification intelligence in motion</h2>
        </div>
        <p className="max-w-xl text-sm leading-7 text-slate-300 xl:text-right">
          Visualize branch coverage, issue density, runtime metrics, and panic risk across every analysis run.
        </p>
      </div>
      <div className="mt-10 grid gap-6 xl:grid-cols-[0.95fr_0.9fr]">
        <div className="space-y-4 rounded-3xl bg-slate-950/90 p-6 shadow-glow">
          {stats.map((item) => (
            <div key={item.label} className="space-y-3">
              <div className="flex items-center justify-between">
                <p className="text-sm text-slate-300">{item.label}</p>
                <p className="text-sm font-semibold text-white">{item.value}</p>
              </div>
              <div className="h-3 overflow-hidden rounded-full bg-slate-900">
                <div
                  className={`h-full rounded-full bg-gradient-to-r ${item.accent}`}
                  style={{ width: `${item.progress * 100}%` }}
                />
              </div>
            </div>
          ))}
        </div>
        <div className="grid gap-4 sm:grid-cols-2">
          <motion.div
            whileHover={{ y: -4 }}
            className="rounded-3xl border border-white/10 bg-gradient-to-br from-slate-950/90 to-slate-900/95 p-6 shadow-soft"
          >
            <p className="text-sm uppercase tracking-[0.3em] text-cyan-300">Panic detection</p>
            <p className="mt-4 text-4xl font-semibold text-white">2 risks</p>
            <p className="mt-3 text-sm leading-7 text-slate-300">Pinpoint the most likely panic vectors before release.</p>
          </motion.div>
          <motion.div
            whileHover={{ y: -4 }}
            className="rounded-3xl border border-white/10 bg-gradient-to-br from-slate-950/90 to-slate-900/95 p-6 shadow-soft"
          >
            <p className="text-sm uppercase tracking-[0.3em] text-cyan-300">Path analysis</p>
            <p className="mt-4 text-4xl font-semibold text-white">127 branches</p>
            <p className="mt-3 text-sm leading-7 text-slate-300">Observe how verification expands across control-flow paths.</p>
          </motion.div>
        </div>
      </div>
    </section>
  );
}
