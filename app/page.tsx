import LandingNavbar from '../components/LandingNavbar';
import HeroSection from '../components/HeroSection';
import AnimatedTerminal from '../components/AnimatedTerminal';
import ToolPreview from '../components/ToolPreview';
import FeatureCards from '../components/FeatureCards';
import AnalyticsPreview from '../components/AnalyticsPreview';
import WorkflowSection from '../components/WorkflowSection';
import LandingFAQ from '../components/LandingFAQ';
import Footer from '../components/Footer';

export default function Home() {
  return (
    <div className="relative overflow-hidden">
      <LandingNavbar />
      <main className="mx-auto max-w-7xl px-6 pb-24 pt-24 sm:px-8 lg:px-10">
        <HeroSection />
        <div className="mt-20 grid gap-8 xl:grid-cols-[0.95fr_0.9fr]">
          <AnimatedTerminal />
          <ToolPreview />
        </div>
        <FeatureCards />
        <AnalyticsPreview />
        <WorkflowSection />
        <LandingFAQ />
      </main>
      <Footer />
    </div>
  );
}
