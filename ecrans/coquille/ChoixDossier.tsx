// Sous « Accueil » : le dossier dont l'appli montre les vidéos. Rien à choisir avec un seul dossier.
import { Folder } from 'lucide-react';
import { Menu } from '../composants/Menu.tsx';
import { choisirDossier, useDossier } from '../donnees/dossierChoisi.ts';
import { useLecture } from '../donnees/useLecture.ts';
import type { Id } from '../plateforme/contrat/Id.ts';
import { DOSSIER, TOUS_LES_DOSSIERS, nomDeDossier } from '../textes/coquille.ts';
import { ACCUEIL } from './rubriques.ts';
import { aller, lien, noterParametres, surUneVideo } from './route.ts';

export function ChoixDossier({ chemin }: { chemin: string }) {
	// Un dossier de sons n'a pas de vidéos à montrer.
	const sources = (useLecture({ type: 'demarrage' }).donnees?.atelier?.sources ?? []).filter(({ usage }) => usage === 'videos');
	const dossier = useDossier();
	if (sources.length < 2) return null;
	const choisir = (id: Id | null) => {
		choisirDossier(id);
		// La vidéo ouverte n'est peut-être pas dans ce dossier, et le filtre de la page parle d'un endroit de l'ancien.
		if (surUneVideo(chemin)) aller(lien(ACCUEIL.chemin));
		else noterParametres({ dossier: null });
	};
	const entree = (id: Id | null, texte: string) => ({ cle: id ?? 'tous', texte, coche: id === (dossier?.id ?? null), faire: () => choisir(id) });
	return <Menu classe="bouton-menu choix-dossier" nom={DOSSIER} texte={dossier ? nomDeDossier(dossier, sources) : TOUS_LES_DOSSIERS} icone={Folder}
		sections={[{ unSeul: true, entrees: [entree(null, TOUS_LES_DOSSIERS)] }, { unSeul: true, entrees: sources.map((une) => entree(une.id, nomDeDossier(une, sources))) }]} />;
}
