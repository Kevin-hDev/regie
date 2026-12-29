import type { MotDit } from '../plateforme/contrat/MotDit.ts';
import type { Phrase } from '../plateforme/contrat/Phrase.ts';
import type { PlaceDesMots } from './sousTitres.ts';

/** Ce qui sépare deux mots, comme `separe` dans `crates/commandes/src/paroles/instants.rs`. */
const ENTRE_MOTS = /[\s\p{Cc}]+/u;

/** Récrit les mots qui sont à cette place ; les autres ne bougent pas. Une phrase vidée n'a plus de mot, et le moteur la refuse : c'est `retirer_phrase` qu'il faut demander. */
export function corrigerPhrase(phrase: Phrase, texte: string, place: PlaceDesMots): Phrase {
	const voulus = texte.split(ENTRE_MOTS).filter((mot) => mot !== '');
	const avant = phrase.mots.slice(place.rang, place.rang + place.nombre);
	const neufs = voulus.length === avant.length ? avant.map((mot, rang) => ({ ...mot, texte: voulus[rang] })) : repartir(voulus, place);
	return { ...phrase, mots: phrase.mots.toSpliced(place.rang, place.nombre, ...neufs), corrigee: true };
}

/** Au prorata de leur longueur, à la milliseconde, comme `repartir` dans `crates/commandes/src/paroles/instants.rs`. */
function repartir(textes: string[], { debut_s, fin_s }: PlaceDesMots): MotDit[] {
	const longueur = (texte: string) => [...texte].length;
	const total = textes.reduce((somme, texte) => somme + longueur(texte), 0);
	let passe = 0;
	// L'arrondi ne sort pas de sa place : le moteur refuse un mot dit après la fin de la phrase.
	const ici = () => Math.max(debut_s, Math.min(fin_s, Math.round((debut_s + ((fin_s - debut_s) * passe) / total) * 1000) / 1000));
	return textes.map((texte) => {
		const de = ici();
		passe += longueur(texte);
		return { debut_s: de, fin_s: ici(), texte };
	});
}
