import { useEffect, useState } from 'react';
import { Layout } from '@/components/layout';
import Dashboard from '@/pages/dashboard';
import DecksPage from '@/pages/decks';
import DeckDetail from '@/pages/deck-detail';
import StudyPage from '@/pages/study';
import StatisticsPage from '@/pages/statistics';
import SettingsPage from '@/pages/settings';

export default function App() {
  const [route, setRoute] = useState<{
    page: string;
    deckId: number | null;
  }>({ page: 'home', deckId: null });

  useEffect(() => {
    const update = () => {
      const path = window.location.pathname;
      const search = window.location.search;
      const params = new URLSearchParams(search);

      if (path === '/' || path === '/home') {
        setRoute({ page: 'home', deckId: null });
      } else if (path === '/decks') {
        setRoute({ page: 'decks', deckId: null });
      } else if (path.startsWith('/decks/')) {
        const id = parseInt(path.split('/').pop() || '', 10);
        setRoute({ page: 'deck-detail', deckId: isNaN(id) ? null : id });
      } else if (path === '/study') {
        setRoute({ page: 'study', deckId: params.has('deck') ? parseInt(params.get('deck')!, 10) : null });
      } else if (path === '/statistics') {
        setRoute({ page: 'statistics', deckId: null });
      } else if (path === '/settings') {
        setRoute({ page: 'settings', deckId: null });
      } else {
        setRoute({ page: 'home', deckId: null });
      }
    };

    update();
    window.addEventListener('popstate', update);
    window.addEventListener('routechange', update);
    return () => {
      window.removeEventListener('popstate', update);
      window.removeEventListener('routechange', update);
    };
  }, []);

  const Content = () => {
    switch (route.page) {
      case 'decks':
        return <DecksPage />;
      case 'deck-detail':
        return route.deckId != null ? <DeckDetail deckId={route.deckId} /> : <div>Invalid deck</div>;
      case 'study':
        return <StudyPage deckId={route.deckId ?? undefined} />;
      case 'statistics':
        return <StatisticsPage />;
      case 'settings':
        return <SettingsPage />;
      default:
        return <Dashboard />;
    }
  };

  return (
    <Layout>
      <Content />
    </Layout>
  );
}
