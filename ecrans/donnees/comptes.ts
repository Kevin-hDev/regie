// Les nombres à droite des rubriques : ce qui attend la personne.
import type { VideoVue } from '../plateforme/contrat/VideoVue.ts';

export type Comptes = { aTrier: number; aFinir: number; retours: number };

export function compter(videos: VideoVue[]): Comptes {
	const combien = (garder: (video: VideoVue) => boolean) => videos.filter(garder).length;
	return {
		aTrier: combien(({ etape }) => etape.type === 'a_trier'),
		aFinir: combien(({ etape }) => etape.type === 'en_cours'),
		retours: combien(({ retours_ouverts }) => retours_ouverts > 0),
	};
}
