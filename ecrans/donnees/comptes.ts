// Ce qui attend la personne : les nombres de la barre et ceux de l'Accueil.
import type { ListeEtapes } from '../plateforme/contrat/ListeEtapes.ts';
import type { VideoVue } from '../plateforme/contrat/VideoVue.ts';
import { estADater, estAFinir, estDansMontages } from './etapes.ts';
import { estProgrammee } from './sorties.ts';

/** `programmees` : les vidéos, pas leurs sorties ; `retours` : les retours ouverts ; `aRetoucher` : les vidéos qui en ont. */
export type Comptes = { montages: number; aTrier: number; aFinir: number; pretes: number; programmees: number; retours: number; aRetoucher: number };

export function compter(videos: VideoVue[], listes: ListeEtapes[]): Comptes {
	const combien = (garder: (video: VideoVue) => boolean) => videos.filter(garder).length;
	return {
		montages: combien(estDansMontages),
		aTrier: combien(({ etape }) => etape.type === 'a_trier'),
		aFinir: combien((video) => estAFinir(video, listes)),
		pretes: combien((video) => estADater(video, listes)),
		programmees: combien(estProgrammee),
		retours: videos.reduce((total, { retours_ouverts }) => total + retours_ouverts, 0),
		aRetoucher: combien(({ retours_ouverts }) => retours_ouverts > 0),
	};
}
