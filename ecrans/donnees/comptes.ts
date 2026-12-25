// Ce qui attend la personne : les nombres de la barre et ceux de l'Accueil.
import type { VideoVue } from '../plateforme/contrat/VideoVue.ts';
import { estProgrammee } from './sorties.ts';

/** `programmees` : les vidéos, pas leurs sorties ; `retours` : les retours ouverts ; `aRetoucher` : les vidéos qui en ont. */
export type Comptes = { aTrier: number; aFinir: number; programmees: number; retours: number; aRetoucher: number };

export function compter(videos: VideoVue[]): Comptes {
	const combien = (garder: (video: VideoVue) => boolean) => videos.filter(garder).length;
	return {
		aTrier: combien(({ etape }) => etape.type === 'a_trier'),
		aFinir: combien(({ etape }) => etape.type === 'en_cours'),
		programmees: combien(estProgrammee),
		retours: videos.reduce((total, { retours_ouverts }) => total + retours_ouverts, 0),
		aRetoucher: combien(({ retours_ouverts }) => retours_ouverts > 0),
	};
}
