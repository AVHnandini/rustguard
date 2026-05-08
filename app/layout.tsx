import type { Metadata } from 'next';
import './globals.css';

export const metadata: Metadata = {
  title: 'RustGuard — Rust Verification & Analysis Platform',
  description: 'Premium Rust verification tooling with Kani, Clippy, Miri, LLVM Coverage, and analytics.',
};

export default function RootLayout({ children }: { children: React.ReactNode }) {
  return (
    <html lang="en">
      <body>{children}</body>
    </html>
  );
}
