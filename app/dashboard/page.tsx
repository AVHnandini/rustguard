import Link from 'next/link';

export default function DashboardPage() {
  return (
    <main className="min-h-screen bg-slate-950 text-slate-100">
      <div className="mx-auto flex min-h-screen max-w-6xl flex-col items-center justify-center px-6 py-24 text-center">
        <div className="rounded-3xl border border-white/10 bg-slate-900/90 p-10 shadow-soft">
          <p className="text-sm uppercase tracking-[0.3em] text-cyan-300">RustGuard Dashboard</p>
          <h1 className="mt-6 text-4xl font-semibold text-white sm:text-5xl">Verification workspace coming soon</h1>
          <p className="mt-4 max-w-2xl text-base leading-7 text-slate-300">
            This page is a placeholder for the RustGuard dashboard. The landing page links now resolve correctly, and the full verification experience can be connected here next.
          </p>
          <div className="mt-10 flex flex-col items-center gap-4 sm:flex-row sm:justify-center">
            <Link
              href="/"
              className="inline-flex rounded-full bg-gradient-to-r from-cyan-400 to-indigo-500 px-6 py-3 text-sm font-semibold text-slate-950 transition hover:scale-[1.01]"
            >
              Back to home
            </Link>
            <a
              href="http://127.0.0.1:3005"
              target="_blank"
              rel="noreferrer"
              className="inline-flex rounded-full border border-white/10 bg-slate-800 px-6 py-3 text-sm font-semibold text-white transition hover:bg-slate-700"
            >
              Open RustGuard server
            </a>
          </div>
        </div>
      </div>
    </main>
  );
}
