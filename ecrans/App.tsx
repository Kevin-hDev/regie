import { Zone } from './composants/Zone.tsx';
import { Coquille } from './coquille/Coquille.tsx';
import { Raccourcis } from './coquille/Raccourcis.tsx';
import { idVideo, useRoute, type Route } from './coquille/route.ts';
import { SansBarre } from './coquille/SansBarre.tsx';
import { useLecture } from './donnees/useLecture.ts';
import { Accueil } from './ecrans/accueil/Accueil.tsx';
import { Lancement } from './ecrans/lancement/Lancement.tsx';
import { Recherche } from './ecrans/recherche/Recherche.tsx';
import { Reglages } from './ecrans/reglages/Reglages.tsx';
import { Retours } from './ecrans/retours/Retours.tsx';
import { Video } from './ecrans/video/Video.tsx';
import { Depot } from './ecrans/videos/Depot.tsx';
import { Videos, estVue } from './ecrans/videos/Videos.tsx';

function EcranDe({ route: { chemin, parametres } }: { route: Route }) {
	if (chemin.startsWith('video/')) return <Video id={idVideo(chemin)} parametres={parametres} />;
	if (chemin.startsWith('videos/')) {
		const vue = chemin.slice('videos/'.length);
		if (estVue(vue)) return <Videos key={vue} vue={vue} />;
	}
	if (chemin === 'retours') return <Retours />;
	if (chemin === 'reglages') return <Reglages />;
	if (chemin === 'recherche') return <Recherche texte={parametres.get('q') ?? ''} />;
	// Toute adresse inconnue mène à l'accueil.
	return <Accueil />;
}

export function App() {
	const route = useRoute();
	const demarrage = useLecture({ type: 'demarrage' });
	if (demarrage.donnees === undefined) return <SansBarre><header className="outils" data-tauri-drag-region /><main><Zone etat={demarrage.etat} vide siVide={null} reessayer={demarrage.reessayer}>{null}</Zone></main></SansBarre>;
	if (demarrage.donnees.atelier === null) return <SansBarre><Lancement /></SansBarre>;
	return (
		<>
			<Coquille chemin={route.chemin} rubrique={route.chemin.startsWith('video/') ? 'videos/finir' : route.chemin}><EcranDe route={route} /></Coquille>
			<Raccourcis />
			<Depot />
		</>
	);
}
