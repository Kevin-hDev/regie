// Les sorties des vidéos, comme les écrans du temps les lisent : une ligne par vidéo et par moment.
import type { Id } from '../plateforme/contrat/Id.ts';
import type { Reseau } from '../plateforme/contrat/Reseau.ts';
import type { SortieVue } from '../plateforme/contrat/SortieVue.ts';
import type { VideoVue } from '../plateforme/contrat/VideoVue.ts';
import { MINUTE_MS } from './useMaintenant.ts';

/** `enLigne` : la personne l'a dit. Sinon `le` est l'heure prévue, même passée. */
export type Sortie = { cle: string; video: VideoVue; le: string; enLigne: boolean; reseaux: Reseau[] };
export type EtatSortie = 'prevue' | 'a_confirmer' | 'en_ligne';

/** La même tant que la vidéo, la minute et l'état ne changent pas. */
export const cleSortie = (video: Id, le: string, enLigne: boolean): string => [video, Math.floor(Date.parse(le) / MINUTE_MS), enLigne].join(' ');

/** La plus ancienne d'abord. Les réseaux d'une vidéo à la même minute tiennent ensemble. */
export function sortiesDe(videos: VideoVue[]): Sortie[] {
	const lues = new Map<string, Sortie>();
	for (const video of videos) {
		for (const { reseau, prevue_le, sortie_le } of video.sorties) {
			const le = sortie_le ?? prevue_le;
			if (le === null) continue;
			const enLigne = sortie_le !== null;
			const cle = cleSortie(video.id, le, enLigne);
			const deja = lues.get(cle);
			if (deja) deja.reseaux.push(reseau);
			else lues.set(cle, { cle, video, le, enLigne, reseaux: [reseau] });
		}
	}
	return [...lues.values()].sort((a, b) => Date.parse(a.le) - Date.parse(b.le));
}

export const etatDe = ({ le, enLigne }: Pick<Sortie, 'le' | 'enLigne'>, maintenant: number): EtatSortie => (enLigne ? 'en_ligne' : Date.parse(le) > maintenant ? 'prevue' : 'a_confirmer');

const attendue = ({ prevue_le, sortie_le }: SortieVue): boolean => prevue_le !== null && sortie_le === null;
/** Une sortie prévue que personne n'a encore dite en ligne, même si son heure est passée. */
export const estProgrammee = ({ sorties }: VideoVue): boolean => sorties.some(attendue);
export const prochaine = (video: VideoVue): Sortie | undefined => sortiesDe([video]).find(({ enLigne }) => !enLigne);
/** Tout ce qui était prévu est en ligne, et la vidéo est encore rangée ailleurs. */
export const estAClasser = (video: VideoVue): boolean => video.etape.type !== 'publiee' && !estProgrammee(video) && video.sorties.some(({ sortie_le }) => sortie_le !== null);

/** Ces réseaux prévus à ce moment ; null : ils quittent le calendrier. */
export function prevoir(sorties: SortieVue[], reseaux: Reseau[], le: string | null): SortieVue[] {
	const autres = sorties.filter(({ reseau }) => !reseaux.includes(reseau));
	return [...autres, ...reseaux.map((reseau) => ({ sortie_le: null, lien: '', ...sorties.find((une) => une.reseau === reseau), reseau, prevue_le: le }))].filter(({ prevue_le, sortie_le }) => prevue_le !== null || sortie_le !== null);
}

/** Le lien de la vidéo sur chaque réseau dont on parle ; vide : pas noté. */
export type Liens = { [reseau in Reseau]?: string };
/** Ces réseaux en ligne depuis ce moment ; null : ils ne le sont pas. */
export function noterEnLigne(sorties: SortieVue[], le: string | null, liens: Liens): SortieVue[] {
	const autres = sorties.filter(({ reseau }) => liens[reseau] === undefined);
	const dites = (Object.keys(liens) as Reseau[]).map((reseau) => ({ prevue_le: null, ...sorties.find((une) => une.reseau === reseau), reseau, sortie_le: le, lien: liens[reseau] ?? '' }));
	return [...autres, ...dites].filter(({ prevue_le, sortie_le }) => prevue_le !== null || sortie_le !== null);
}
