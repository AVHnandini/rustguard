'use client';

import { motion } from 'framer-motion';
import { ShieldCheck, Wrench, Cpu, Layers, Zap, Activity } from 'lucide-react';

const features = [
  {
    icon: ShieldCheck,
    title: 'Kani BMC',
    description: 'Bounded model checking for Rust assertions, safety properties, and formal verification workflows.',
  },
  {
    icon: Wrench,
    title: 'Clippy Analyzer',
    description: 'Automated linting and code hygiene with Rust’s standard analyzer toolchain.',
  },
  {
    icon: Cpu,
    title: 'Miri Memory Checker',
    description: 'Detect undefined behavior, invalid pointer usage, and allocation issues in Rust code.',
  },
  {
    icon: Layers,
    title: 'LLVM Coverage',
    description: 'Deep coverage reports with cargo-llvm-cov for branch and path analysis visibility.',
  },
  {
    icon: Zap,
    title: 'Branch Exploration',
    description: 'Evaluate complex control-flow paths and identify unreachable or risky branches.',
  },
  {
    icon: Activity,
    title: 'Verification Analytics',
    description: 'Live dashboards, trend insights, and issue summaries for every analysis run.',
  },
];

export default function FeatureCards() {
  return (
    <section className="mt-20" id="features">
      <div className="flex flex-col gap-4 md:flex-row md:items-end md:justify-between">
        <div>
          <p className="text-sm uppercase tracking-[0.3em] text-cyan-300">Core capabilities</p>
          <h2 className="mt-3 text-3xl font-semibold text-white sm:text-4xl">Verification tools built for modern Rust workflows</h2>
        </div>
        <p className="max-w-xl text-sm leading-7 text-slate-300 md:text-right">
          RustGuard unites every essential toolchain step into a single secure platform, so teams can verify, test, and ship Rust code with confidence.
        </p>
      </div>
      <div className="mt-10 grid gap-5 sm:grid-cols-2 xl:grid-cols-3">
        {features.map((feature, index) => {
          const Icon = feature.icon;
          return (
            <motion.article
              key={feature.title}
              whileHover={{ y: -6, scale: 1.01 }}
              transition={{ type: 'spring', stiffness: 220, damping: 18 }}
              className="group rounded-3xl border border-white/10 bg-slate-950/85 p-6 shadow-soft"
            >
              <div className="mb-5 inline-flex h-12 w-12 items-center justify-center rounded-3xl bg-gradient-to-br from-indigo-500 to-cyan-300 text-white shadow-glow">
                <Icon className="h-6 w-6" />
              </div>
              <h3 className="text-xl font-semibold text-white">{feature.title}</h3>
              <p className="mt-3 text-sm leading-7 text-slate-300">{feature.description}</p>
              <div className="mt-6 inline-flex items-center gap-2 text-sm font-semibold text-cyan-300">
                <span>Learn more</span>
                <span aria-hidden="true">→</span>
              </div>
            </motion.article>
          );
        })}
      </div>
    </section>
  );
}
