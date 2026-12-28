// Chaque composant dans chacun de ses états, pour les captures et le contrôle d'accessibilité. Jamais livrée.
import { createRoot } from 'react-dom/client';
import { FournirAvis } from '../composants/Avis.tsx';
import { Commandes } from './Commandes.tsx';
import { Etats } from './Etats.tsx';
import { Listes } from './Listes.tsx';
import { Medias } from './Medias.tsx';
import '../theme/theme.css';
import '../theme/clair.css';
import '../theme/base.css';
import './planche.css';

createRoot(document.getElementById('racine')!).render(
	<FournirAvis>
		<main className="planche defile">
			<h1>Planche des composants</h1>
			<Commandes />
			<Etats />
			<Listes />
			<Medias />
		</main>
	</FournirAvis>,
);
