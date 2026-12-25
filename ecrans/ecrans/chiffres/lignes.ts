// Les sorties en ligne et leurs chiffres, mis à plat pour le graphique et le tableau.
import type { Chiffres } from '../../plateforme/contrat/Chiffres.ts';
import type { Id } from '../../plateforme/contrat/Id.ts';
import type { LigneChiffres } from '../../plateforme/contrat/LigneChiffres.ts';
import type { Reseau } from '../../plateforme/contrat/Reseau.ts';
import type { VideoVue } from '../../plateforme/contrat/VideoVue.ts';
import type { Mesure } from '../../textes/chiffres.ts';

export type Ligne = { cle: string; video: Id; reseau: Reseau; titre: string; le: string; releve_le: string | null; /** Absentes du dernier relevé : leur valeur vient d'un plus ancien. */ anciennes: Mesure[] } & Chiffres;
export type Periode = '30' | '90' | '365' | 'tout';

const JOUR_MS = 86_400_000;

export function lignesDe(sorties: LigneChiffres[], videos: VideoVue[]): Ligne[] {
	const titres = new Map(videos.map(({ id, titre }) => [id, titre]));
	return sorties.flatMap(({ video, reseau, sortie_le, dernier, chiffres }) => {
		const titre = titres.get(video);
		const anciennes = (Object.keys(chiffres) as Mesure[]).filter((mesure) => chiffres[mesure] !== null && dernier?.chiffres[mesure] == null);
		return titre === undefined ? [] : [{ cle: `${video}/${reseau}`, video, reseau, titre, le: sortie_le, releve_le: dernier?.le ?? null, anciennes, ...chiffres }];
	});
}

/** Le début de la période. « Tout » part de la plus ancienne sortie, à un jour au moins : un axe a toujours une largeur. */
export function depuis(periode: Periode, lignes: Ligne[], maintenant: number): number {
	if (periode !== 'tout') return maintenant - Number(periode) * JOUR_MS;
	return lignes.reduce((debut, { le }) => Math.min(debut, Date.parse(le)), maintenant - JOUR_MS);
}
