'use client';

import { motion } from 'framer-motion';
import { Code2, UploadCloud, SlidersHorizontal, Activity, BarChart3 } from 'lucide-react';

export default function ToolPreview() {
  return (
    <motion.section
      id="tools"
      initial={{ opacity: 0, y: 16 }}
      animate={{ opacity: 1, y: 0 }}
      transition={{ duration: 0.7, delay: 0.1 }}
      className="rounded-3xl border border-white/10 bg-slate-950/95 p-6 shadow-soft"
    >
      <div className="mb-6 flex items-center justify-between gap-4">
        <div>
          <p className="text-sm uppercase tracking-[0.24em] text-cyan-300">Dashboard preview</p>
          <h2 className="text-2xl font-semibold text-white">RustGuard verification studio</h2>
        </div>
        <div className="rounded-full border border-white/10 bg-white/5 px-4 py-2 text-sm text-slate-200">
          Live preview
        </div>
      </div>
      <div className="grid gap-4 rounded-3xl border border-white/10 bg-gradient-to-br from-slate-950/90 via-slate-900/90 to-slate-950/95 p-4 md:grid-cols-[0.95fr_1.05fr]">
        <div className="space-y-5">
          <div className="rounded-3xl border border-white/10 bg-slate-950/80 p-4 shadow-glow">
            <div className="mb-4 flex items-center justify-between text-sm text-slate-300">
              <span className="font-medium text-white">Upload file</span>
              <UploadCloud className="h-4 w-4 text-cyan-400" />
            </div>
            <div className="rounded-2xl border border-white/10 bg-slate-900/90 px-4 py-5 text-sm text-slate-300">
              <p className="font-medium text-white">main.rs</p>
              <p className="mt-2 text-xs text-slate-400">Rust source selected for verification and analysis</p>
            </div>
          </div>
          <div className="rounded-3xl border border-white/10 bg-slate-950/80 p-4 shadow-glow">
            <div className="mb-4 flex items-center justify-between text-sm text-slate-300">
              <span className="font-medium text-white">Tool configuration</span>
              <SlidersHorizontal className="h-4 w-4 text-violet-400" />
            </div>
            <div className="space-y-3 text-sm text-slate-300">
              <div className="rounded-2xl bg-slate-900/80 p-3">
                <p className="font-medium text-white">Verification suite</p>
                <p className="text-slate-400">Kani BMC + Clippy + Miri</p>
              </div>
              <div className="rounded-2xl bg-slate-900/80 p-3">
                <p className="font-medium text-white">Coverage</p>
                <p className="text-slate-400">cargo-llvm-cov</p>
              </div>
            </div>
          </div>
          <a
            href="/dashboard"
            className="inline-flex w-full items-center justify-center rounded-full bg-gradient-to-r from-indigo-500 to-cyan-400 px-5 py-3 text-sm font-semibold text-slate-950 transition hover:scale-[1.01]"
          >
            View Analytics
          </a>
        </div>
        <div className="rounded-3xl border border-white/10 bg-slate-950/80 p-4 shadow-glow">
          <div className="mb-4 flex items-center justify-between text-sm text-slate-400">
            <span className="font-medium text-white">Terminal output</span>
            <Activity className="h-4 w-4 text-cyan-300" />
          </div>
          <div className="space-y-3 rounded-3xl bg-slate-900/90 p-4 text-sm text-slate-300 shell-line">
            <div className="rounded-2xl bg-slate-950/80 p-3">
              <p className="text-cyan-300">$ cargo verify --all</p>
            </div>
            <div className="rounded-2xl bg-slate-950/80 p-3">
              <p>Clippy checks passed</p>
              <p className="text-slate-400">Memory safety validated with Miri</p>
            </div>
            <div className="grid gap-3 sm:grid-cols-2">
              <div className="rounded-2xl bg-slate-900/80 p-3">
                <p className="text-slate-300">Branch coverage</p>
                <p className="mt-2 font-semibold text-white">92%</p>
              </div>
              <div className="rounded-2xl bg-slate-900/80 p-3">
                <p className="text-slate-300">Issues found</p>
                <p className="mt-2 font-semibold text-white">4</p>
              </div>
            </div>
          </div>
          <div className="mt-4 rounded-3xl bg-slate-950/90 p-4 text-sm text-slate-300">
            <div className="mb-3 flex items-center justify-between text-slate-400">
              <span>Rust source editor</span>
              <span className="rounded-full bg-white/5 px-2 py-1 text-[11px] uppercase tracking-[0.24em] text-slate-400">.rs</span>
            </div>
            <pre className="max-h-48 overflow-hidden rounded-2xl bg-slate-900 p-4 text-[13px] leading-6 text-slate-200">
              <code>{`fn main() {
  assert!(check_balance(0));
}

fn check_balance(value: i32) -> bool {
  value >= 0 && compute_risk(value)
}`}</code>
            </pre>
          </div>
        </div>
      </div>
    </motion.section>
  );
}
