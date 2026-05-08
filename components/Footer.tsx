export default function Footer() {
  return (
    <footer className="mt-24 border-t border-white/10 bg-slate-950/80 py-10">
      <div className="mx-auto flex max-w-7xl flex-col gap-8 px-6 sm:px-8 lg:px-10 xl:flex-row xl:items-center xl:justify-between">
        <div>
          <p className="text-xl font-semibold text-white">RustGuard</p>
          <p className="mt-2 max-w-md text-sm leading-7 text-slate-400">Rust Verification & Analysis Platform</p>
        </div>
        <div className="flex flex-wrap items-center gap-5 text-sm text-slate-300">
          <a href="https://github.com" className="transition hover:text-white">
            GitHub
          </a>
          <a href="/docs" className="transition hover:text-white">
            Documentation
          </a>
          <a href="mailto:support@rustguard.dev" className="transition hover:text-white">
            Contact
          </a>
        </div>
      </div>
    </footer>
  );
}
