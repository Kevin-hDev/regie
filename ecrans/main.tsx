import { createRoot } from 'react-dom/client';
import { App } from './App.tsx';
import { FournirAvis } from './composants/Avis.tsx';
import { FournirDonnees } from './donnees/FournirDonnees.tsx';
import { FournirPlateforme } from './plateforme/contexte.tsx';
import './theme/theme.css';
import './theme/base.css';

createRoot(document.getElementById('racine')!).render(<FournirPlateforme><FournirDonnees><FournirAvis><App /></FournirAvis></FournirDonnees></FournirPlateforme>);
