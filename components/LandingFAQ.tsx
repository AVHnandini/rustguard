'use client';

import { useState } from 'react';
import { motion, AnimatePresence } from 'framer-motion';
import { ChevronDown } from 'lucide-react';

const faqs = [
  {
    question: 'What is RustGuard?',
    answer:
      'RustGuard is a premium Rust verification and testing platform that combines Kani BMC, Clippy, Miri, cargo-llvm-cov, and analytics to validate Rust applications.',
  },
  {
    question: 'Which Rust tools are supported?',
    answer: 'RustGuard supports Kani BMC, Clippy Analyzer, Miri Memory Checker, cargo-llvm-cov, and branch/path analytics for comprehensive verification flows.',
  },
  {
    question: 'What is Kani BMC?',
    answer: 'Kani BMC is a bounded model checking tool for Rust that verifies assertion safety, panic avoidance, and control-flow constraints over bounded program executions.',
  },
  {
    question: 'What bugs can RustGuard detect?',
    answer: 'RustGuard detects assertion failures, panics, undefined behavior, memory safety issues, unreachable branches, and coverage gaps across Rust code.',
  },
  {
    question: 'What is branch coverage?',
    answer: 'Branch coverage measures how many decision paths were executed during verification, helping teams find hidden logic gaps and undiscovered conditions.',
  },
  {
    question: 'How does View Analytics work?',
    answer: 'The analytics view surfaces coverage metrics, issue summaries, runtime performance, and branch exploration results in a polished dashboard format.',
  },
  {
    question: 'Is RustGuard only for Rust?',
    answer: 'Yes. RustGuard is designed exclusively for Rust projects, focusing on Rust verification, testing, and safety analysis.',
  },
];

export default function LandingFAQ() {
  const [active, setActive] = useState(0);

  return (
    <section id="faq" className="mt-20 rounded-3xl border border-white/10 bg-slate-950/95 p-8 shadow-soft">
      <div className="flex flex-col gap-4 md:flex-row md:items-end md:justify-between">
        <div>
          <p className="text-sm uppercase tracking-[0.3em] text-cyan-300">FAQ</p>
          <h2 className="mt-3 text-3xl font-semibold text-white sm:text-4xl">Questions answered</h2>
        </div>
        <p className="max-w-xl text-sm leading-7 text-slate-300 md:text-right">
          Clear answers to the most common RustGuard platform questions.
        </p>
      </div>
      <div className="mt-8 space-y-3">
        {faqs.map((item, index) => (
          <div key={item.question} className="overflow-hidden rounded-3xl border border-white/10 bg-slate-950/85">
            <button
              type="button"
              onClick={() => setActive(active === index ? -1 : index)}
              className="flex w-full items-center justify-between px-6 py-5 text-left text-white transition hover:bg-slate-900/80"
            >
              <span>{item.question}</span>
              <ChevronDown
                className={`h-5 w-5 transition-transform duration-300 ${active === index ? 'rotate-180' : 'rotate-0'}`}
              />
            </button>
            <AnimatePresence initial={false}>
              {active === index ? (
                <motion.div
                  initial={{ height: 0, opacity: 0 }}
                  animate={{ height: 'auto', opacity: 1 }}
                  exit={{ height: 0, opacity: 0 }}
                  transition={{ duration: 0.25, ease: 'easeOut' }}
                  className="px-6 pb-5 text-sm leading-7 text-slate-300"
                >
                  <p>{item.answer}</p>
                </motion.div>
              ) : null}
            </AnimatePresence>
          </div>
        ))}
      </div>
    </section>
  );
}
