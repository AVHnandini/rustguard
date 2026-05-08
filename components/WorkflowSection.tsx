'use client';

import { motion } from 'framer-motion';

const steps = [
  {
    step: '01',
    title: 'Upload Rust File',
    description: 'Add your source file and begin analysis with a secure upload experience.',
  },
  {
    step: '02',
    title: 'Select Verification Tool',
    description: 'Choose Kani, Clippy, Miri, or coverage analysis based on the goal.',
  },
  {
    step: '03',
    title: 'Execute Analysis',
    description: 'Run verification and watch branch exploration, coverage, and bug detection.',
  },
  {
    step: '04',
    title: 'Detect Bugs',
    description: 'Capture assertion failures, panics, invalid memory states, and undefined behavior.',
  },
  {
    step: '05',
    title: 'View Analytics & Reports',
    description: 'Review results with charts, trend signals, and verification summaries.',
  },
];

export default function WorkflowSection() {
  return (
    <section className="mt-20 rounded-3xl border border-white/10 bg-slate-950/95 p-8 shadow-soft">
      <div className="flex flex-col gap-4 lg:flex-row lg:items-end lg:justify-between">
        <div>
          <p className="text-sm uppercase tracking-[0.3em] text-cyan-300">Workflow</p>
          <h2 className="mt-3 text-3xl font-semibold text-white sm:text-4xl">From upload to verification insights</h2>
        </div>
        <p className="max-w-lg text-sm leading-7 text-slate-300 lg:text-right">
          Every step is designed to feel intuitive, transparent, and aligned with real Rust verification workflows.
        </p>
      </div>
      <div className="mt-10 grid gap-5 lg:grid-cols-5">
        {steps.map((item) => (
          <motion.div
            key={item.step}
            whileHover={{ y: -6 }}
            className="rounded-3xl border border-white/10 bg-slate-950/85 p-6 shadow-soft"
          >
            <div className="mb-4 inline-flex h-12 w-12 items-center justify-center rounded-3xl bg-gradient-to-br from-cyan-400 to-indigo-500 text-sm font-semibold text-slate-950">
              {item.step}
            </div>
            <h3 className="text-lg font-semibold text-white">{item.title}</h3>
            <p className="mt-3 text-sm leading-7 text-slate-300">{item.description}</p>
          </motion.div>
        ))}
      </div>
    </section>
  );
}
