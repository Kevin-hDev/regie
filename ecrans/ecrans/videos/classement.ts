// Changer d'étape ou retirer : un geste, un avis, et son « Annuler ».
import { useQueryClient } from '@tanstack/react-query';
import { useCallback } from 'react';
import { useAvis } from '../../composants/Avis.tsx';
import type { Entree, Section } from '../../composants/Menu.tsx';
import { poserEtape } from '../../donnees/relecture.ts';
import { useAction } from '../../donnees/useAction.ts';
import { useAnnulation } from '../../donnees/useAnnulation.ts';
import type { Etape } from '../../plateforme/contrat/Etape.ts';
import type { Id } from '../../plateforme/contrat/Id.ts';
import type { ListeEtapes } from '../../plateforme/contrat/ListeEtapes.ts';
import type { VideoVue } from '../../plateforme/contrat/VideoVue.ts';
import { enErreur } from '../../plateforme/plateforme.ts';
import { ETAPES_FIXES, PIECES, classees, nomEtape, retirees } from '../../textes/videos.ts';
import { cleEtape } from './filtres.ts';
import { enjambes } from './manques.ts';

export function useClassement(videos: VideoVue[], listes: ListeEtapes[]) {
	const client = useQueryClient();
	const { agir, enCours } = useAction();
	const dire = useAvis();
	const { direAvecAnnuler } = useAnnulation();
	const direErreur = useCallback((cause: unknown) => dire(enErreur(cause).message, { erreur: true }), [dire]);

	const classer = async (ids: Id[], etape: Etape) => {
		const voulus = new Set(ids);
		const changees = videos.filter((video) => voulus.has(video.id) && cleEtape(video.etape) !== cleEtape(etape));
		if (changees.length === 0) return;
		const manquait = [...new Set(changees.flatMap((video) => enjambes(video, etape, listes)))].map((quoi) => PIECES[quoi]);
		try {
			const fait = await agir({ type: 'classer', videos: changees.map(({ id }) => id), etape });
			poserEtape(client, ids, etape);
			direAvecAnnuler(classees(changees.length, nomEtape(etape, listes), manquait), fait);
		} catch (cause) {
			direErreur(cause);
		}
	};

	const retirer = async (ids: Id[]) => {
		try {
			direAvecAnnuler(retirees(ids.length), await agir({ type: 'retirer_videos', videos: ids }));
		} catch (cause) {
			direErreur(cause);
		}
	};
	return { classer, retirer, enCours };
}

type Options = { fins?: Exclude<Etape['type'], 'en_cours'>[]; actuelle?: Etape };

/** Les choix d'un menu « Changer d'étape » : les étapes de chaque liste, puis les fins. Avec `actuelle`, elle porte la coche. */
export function sectionsEtapes(listes: ListeEtapes[], choisir: (etape: Etape) => void, { fins = ['publiee', 'abandonnee'], actuelle }: Options = {}): Section[] {
	const entree = (etape: Etape, texte: string): Entree => ({ cle: cleEtape(etape), texte, faire: () => choisir(etape), ...(actuelle && { coche: cleEtape(etape) === cleEtape(actuelle) }) });
	const sections: Section[] = listes.map((liste) => ({ titre: liste.nom, unSeul: true, entrees: liste.etapes.map(({ id, nom }) => entree({ type: 'en_cours', liste: liste.id, etape: id }, nom)) }));
	return fins.length === 0 ? sections : [...sections, { unSeul: true, entrees: fins.map((type) => entree({ type }, ETAPES_FIXES[type])) }];
}
