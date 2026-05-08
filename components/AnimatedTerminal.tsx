'use client';

import { motion } from 'framer-motion';
import { useEffect, useState } from 'react';

const terminalLines = [
  '$ cargo kani',
  'Verifying Rust program...',
  'Assertions checked: 18',
  'Potential panics: 2',
  'Branches explored: 127',
  'Verification complete.',
];

export default function AnimatedTerminal() {
  const [displayLines, setDisplayLines] = useState<string[]>(['']);
  const [lineIndex, setLineIndex] = useState(0);
  const [charIndex, setCharIndex] = useState(0);
  const [isDone, setIsDone] = useState(false);

  useEffect(() => {
    if (lineIndex >= terminalLines.length) {
      setIsDone(true);
      return;
    }

    const timeout = setTimeout(() => {
      const current = terminalLines[lineIndex];
      if (charIndex < current.length) {
        const next = [...displayLines];
        next[lineIndex] = current.slice(0, charIndex + 1);
        setDisplayLines(next);
        setCharIndex(charIndex + 1);
      } else {
        setDisplayLines((lines) => [...lines, '']);
        setLineIndex(lineIndex + 1);
        setCharIndex(0);
      }
    }, charIndex === 0 ? 400 : 40);

    return () => clearTimeout(timeout);
  }, [charIndex, displayLines, lineIndex]);

  return (
    <motion.section
      id="terminal"
      initial={{ opacity: 0, y: 16 }}
      animate={{ opacity: 1, y: 0 }}
      transition={{ duration: 0.7, ease: 'easeOut' }}
      className="terminal-panel rounded-[32px] border border-white/10 p-6 shadow-soft"
    >
      <div className="mb-6 flex items-center justify-between text-sm text-slate-400">
        <div className="flex items-center gap-2">
          <span className="h-3 w-3 rounded-full bg-rose-400" />
          <span className="h-3 w-3 rounded-full bg-amber-400" />
          <span className="h-3 w-3 rounded-full bg-emerald-400" />
        </div>
        <span className="rounded-full border border-white/10 bg-white/5 px-3 py-1 text-xs uppercase tracking-[0.24em] text-slate-400">
          rustguard shell
        </span>
      </div>
      <div className="space-y-3 rounded-3xl bg-slate-950/90 p-5 text-sm text-slate-200 shadow-glow">
        {displayLines.map((line, index) => (
          <div key={index} className="shell-line leading-7">
            {index === lineIndex && !isDone ? (
              <>
                <span>{line}</span>
                <span className="inline-block h-5 w-1 animate-blink bg-cyan-300 align-middle" />
              </>
            ) : (
              <span>{line}</span>
            )}
          </div>
        ))}
      </div>
    </motion.section>
  );
}
