import type { MotDit } from '../plateforme/contrat/MotDit.ts';
import type { Phrase } from '../plateforme/contrat/Phrase.ts';

/** Ce qui sépare deux mots, comme `separe` dans `crates/commandes/src/paroles/instants.rs`. */
const ENTRE_MOTS = /[\s\p{Cc}]+/u;

/** Une phrase vidée n'a plus de mot, et le moteur la refuse : c'est `retirer_phrase` qu'il faut demander. */
export function corrigerPhrase(phrase: Phrase, texte: string): Phrase {
	const voulus = texte.split(ENTRE_MOTS).filter((mot) => mot !== '');
	const mots = voulus.length === phrase.mots.length ? phrase.mots.map((mot, rang) => ({ ...mot, texte: voulus[rang] })) : repartir(voulus, phrase);
	return { ...phrase, mots, corrigee: true };
}

/** Au prorata de leur longueur, à la milliseconde, comme `repartir` dans `crates/commandes/src/paroles/instants.rs`. */
function repartir(textes: string[], { debut_s, fin_s }: Phrase): MotDit[] {
	const longueur = (texte: string) => [...texte].length;
	const total = textes.reduce((somme, texte) => somme + longueur(texte), 0);
	let passe = 0;
	// L'arrondi ne sort pas de la phrase : le moteur refuse un mot dit après sa fin.
	const ici = () => Math.max(debut_s, Math.min(fin_s, Math.round((debut_s + ((fin_s - debut_s) * passe) / total) * 1000) / 1000));
	return textes.map((texte) => {
		const de = ici();
		passe += longueur(texte);
		return { debut_s: de, fin_s: ici(), texte };
	});
}
