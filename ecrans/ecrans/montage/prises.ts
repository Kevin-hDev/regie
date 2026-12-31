// Les voix enregistrées dans Régie, retenues sur cette machine : seules celles-là se « refont ».
import { lirePreference, noterPreference } from '../../donnees/preferences.ts';
import type { Id } from '../../plateforme/contrat/Id.ts';
import type { Montage } from '../../plateforme/contrat/Montage.ts';

const CLE = 'montage-prises';
const MAX = 200;

const lues = (): Id[] => {
	const lu = lirePreference(CLE);
	return typeof lu === 'string' && lu !== '' ? lu.split(' ') : [];
};
export const estEnregistree = (media: Id): boolean => lues().includes(media);
export const voixDe = ({ pistes }: Montage): Set<Id> => new Set(pistes.filter(({ sorte }) => sorte === 'voix').flatMap(({ parties }) => parties.map(({ morceau }) => morceau)));
/** Les voix posées quand la prise est partie ; `null` : aucune prise n'arrive. Hors de l'écran : refaire une voix le démonte. */
let attendues: ReadonlySet<Id> | null = null;
export const attendrePrise = (avant: ReadonlySet<Id> | null): void => { attendues = avant; };
/** La voix nouvelle vient de la prise. */
export function regarderPrises(montage: Montage): void {
	const avant = attendues;
	if (avant === null) return;
	const neuves = [...voixDe(montage)].filter((media) => !avant.has(media));
	if (neuves.length === 0) return;
	attendues = null;
	noterPreference(CLE, [...lues(), ...neuves].slice(-MAX).join(' '));
}
