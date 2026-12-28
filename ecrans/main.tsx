import { createRoot } from 'react-dom/client';
import { choisirLangue } from './langue/choisir.ts';
import { creerPlateforme, FournirPlateforme } from './plateforme/contexte.tsx';
import './theme/theme.css';
import './theme/clair.css';
import './theme/base.css';

const plateforme = creerPlateforme();
// Les textes des écrans se lisent au chargement de leurs fichiers : la langue d'abord, eux ensuite.
await choisirLangue(plateforme);
const [{ App }, { FournirAvis }, { FournirDonnees }] = await Promise.all([import('./App.tsx'), import('./composants/Avis.tsx'), import('./donnees/FournirDonnees.tsx')]);

createRoot(document.getElementById('racine')!).render(<FournirPlateforme plateforme={plateforme}><FournirDonnees><FournirAvis><App /></FournirAvis></FournirDonnees></FournirPlateforme>);
