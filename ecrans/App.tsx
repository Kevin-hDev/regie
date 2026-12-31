import { useRef } from 'react';
import { Zone } from './composants/Zone.tsx';
import { AvisIa } from './coquille/AvisIa.tsx';
import { Barriere } from './coquille/Barriere.tsx';
import { Coquille } from './coquille/Coquille.tsx';
import { useOnglets } from './coquille/onglets.ts';
import { Raccourcis } from './coquille/Raccourcis.tsx';
import { idVideo, useRoute, type Route } from './coquille/route.ts';
import { SansBarre } from './coquille/SansBarre.tsx';
import { useLecture } from './donnees/useLecture.ts';
import { VERSION_RELUE_S } from './plateforme/contrat/bornes.ts';
import { Accueil } from './ecrans/accueil/Accueil.tsx';
import { Automations } from './ecrans/automations/Automations.tsx';
import { Bibliotheque } from './ecrans/bibliotheque/Bibliotheque.tsx';
import { rayonDe } from './ecrans/bibliotheque/rayons.ts';
import { Calendrier } from './ecrans/calendrier/Calendrier.tsx';
import { Erreurs } from './ecrans/erreurs/Erreurs.tsx';
import { Chiffres } from './ecrans/chiffres/Chiffres.tsx';
import { Idees } from './ecrans/idees/Idees.tsx';
import { AtelierRefuse } from './ecrans/lancement/AtelierRefuse.tsx';
import { Lancement } from './ecrans/lancement/Lancement.tsx';
import { Recherche } from './ecrans/recherche/Recherche.tsx';
import { Reglages } from './ecrans/reglages/Reglages.tsx';
import { categorieDe } from './ecrans/reglages/categories.ts';
import { Retours } from './ecrans/retours/Retours.tsx';
import { Video } from './ecrans/video/Video.tsx';
import { Montage } from './ecrans/montage/Montage.tsx';
import { AvisExport } from './ecrans/montage/export/AvisExport.tsx';
import { SuiviExport } from './ecrans/montage/export/SuiviExport.tsx';
import { FeuilleEnvoi } from './ecrans/envoi/FeuilleEnvoi.tsx';
import { EcranMenage } from './ecrans/menage/EcranMenage.tsx';
import { SuiviMetricool } from './ecrans/metricool/SuiviMetricool.tsx';
import { BoiteAOutils } from './ecrans/outils/BoiteAOutils.tsx';
import { Depot } from './ecrans/videos/Depot.tsx';
import { Videos, estVue } from './ecrans/videos/Videos.tsx';

function EcranDe({ route: { chemin, parametres } }: { route: Route }) {
	if (chemin.startsWith('video/')) return <Video id={idVideo(chemin)} parametres={parametres} />;
	// La clé : d'un montage à l'autre, ce qu'on tenait ne suit pas.
	if (chemin.startsWith('montage/')) return <Montage key={chemin} id={idVideo(chemin)} />;
	if (chemin.startsWith('videos/')) {
		const vue = chemin.slice('videos/'.length);
		if (estVue(vue)) return <Videos key={vue} vue={vue} />;
	}
	if (chemin === 'calendrier') return <Calendrier parametres={parametres} />;
	if (chemin === 'retours') return <Retours />;
	if (chemin === 'automations') return <Automations />;
	if (chemin === 'outils') return <BoiteAOutils />;
	if (chemin === 'menage') return <EcranMenage />;
	if (chemin === 'erreurs') return <Erreurs />;
	if (chemin === 'chiffres') return <Chiffres parametres={parametres} />;
	if (chemin === 'idees') return <Idees parametres={parametres} />;
	if (chemin.split('/')[0] === 'reglages') return <Reglages categorie={categorieDe(chemin)} />;
	if (chemin === 'recherche') return <Recherche texte={parametres.get('q') ?? ''} />;
	const rayon = rayonDe(chemin);
	if (rayon !== undefined) return <Bibliotheque key={rayon} rayon={rayon} />;
	// Toute adresse inconnue mène à l'accueil.
	return <Accueil />;
}

export function App() {
	const route = useRoute();
	const onglet = useOnglets().choisi;
	const demarrage = useLecture({ type: 'demarrage' });
	// D'ici, elle se relit même quand la barre est refermée. Le moteur, lui, ne redemande à GitHub qu'après une heure.
	useLecture({ type: 'version' }, { relueMs: VERSION_RELUE_S * 1000 / 4 });
	const lancement = useRef(false);
	if (demarrage.donnees === undefined) {
		const { etat, reessayer } = demarrage;
		// Comme le premier lancement, cet écran part avec le bouton qui avait le clavier : la suite le reprend.
		if (etat.erreur) lancement.current = true;
		return (
			<SansBarre>
				<header className="outils" data-tauri-drag-region />
				<main>{etat.erreur ? <AtelierRefuse cause={etat.erreur.message} reessayer={reessayer} /> : <Zone etat={etat} vide siVide={null} reessayer={reessayer}>{null}</Zone>}</main>
			</SansBarre>
		);
	}
	if (demarrage.donnees.atelier === null) {
		lancement.current = true;
		return <SansBarre><Lancement /></SansBarre>;
	}
	return (
		<>
			<Coquille apresLancement={lancement.current} chemin={route.chemin}>
				<SuiviMetricool>
					<Barriere key={onglet} adresse={`${route.chemin}?${route.parametres}`}><EcranDe route={route} /></Barriere>
				</SuiviMetricool>
			</Coquille>
			<Raccourcis />
			<AvisIa />
			<Depot />
			<FeuilleEnvoi />
			<SuiviExport />
			<AvisExport />
		</>
	);
}
