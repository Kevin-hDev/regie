// Ce qu'un sous-titre écrit à un instant : toute la phrase ou quelques mots, ceux qui paraissent, et celui qui se dit.
import type { SousTitres } from '../plateforme/contrat/SousTitres.ts';
import { FONDU_S, fondre } from './animations.ts';
import { compterMots } from './composition.ts';
import type { PhraseVue } from './sousTitres.ts';

export type MotsDits = { texte: string; vus: number; /** Voir `Vu`. */ dits?: number[]; opacite: number };
type Mots = PhraseVue['mots'];

const ecrits = (mots: Mots) => mots.map((mot) => mot.texte).join(' ');

/** En parts égales à un mot près : sept mots par trois font 3, 2 et 2, pas un mot seul à la fin. */
function groupes(mots: Mots, au_plus: number): Mots[] {
	const combien = Math.ceil(mots.length / au_plus);
	const [petit, reste] = [Math.floor(mots.length / combien), mots.length % combien];
	return Array.from({ length: combien }, (_, rang) => mots.slice(rang * petit + Math.min(rang, reste), (rang + 1) * petit + Math.min(rang + 1, reste)));
}

/** Les mots qu'on voit à la fois, à cet instant. */
export function groupeA({ mots }: PhraseVue, auPlus: number | null | undefined, t: number): Mots {
	if (!auPlus) return mots;
	const tous = groupes(mots, auPlus);
	return tous.findLast(([premier]) => premier.debut_s <= t) ?? tous[0];
}

/** null : aucun mot n'est encore dit. */
export function motsDits(phrase: PhraseVue, { style: { accent, mots_affiches, fondu_mots }, mot_par_mot }: SousTitres, t: number): MotsDits | null {
	const mots = groupeA(phrase, mots_affiches, t);
	const venu = (debut_s: number) => (fondu_mots ? fondre((t - debut_s) / FONDU_S) : 1);
	const entames = mots.filter(({ debut_s }) => debut_s <= t);
	const dernier = entames.at(-1);
	// Un mot corrigé à la main peut en être devenu deux : on compte ceux qui s'écrivent.
	const combien = compterMots(ecrits(mots));
	const vus = mot_par_mot ? compterMots(ecrits(entames.slice(0, -1))) + (dernier ? compterMots(dernier.texte) * venu(dernier.debut_s) : 0) : combien;
	if (vus === 0) return null;
	const accentue = accent && (accent.couleur || accent.cadre || accent.agrandi);
	const dits = accentue ? mots.flatMap((mot, rang) => {
		const la = rang === entames.length - 1 ? venu(mot.debut_s) : rang >= entames.length ? 0 : accent.reste ? 1 : rang === entames.length - 2 ? 1 - venu(dernier!.debut_s) : 0;
		return Array<number>(compterMots(mot.texte)).fill(la);
	}) : undefined;
	const depuis = mots[0] === phrase.mots[0] ? phrase.debut_s : mots[0].debut_s;
	// Ensemble, c'est leur image entière qui paraît, sans se récrire.
	return { texte: ecrits(mots), vus, ...(dits && { dits }), opacite: mot_par_mot ? 1 : venu(depuis) };
}
