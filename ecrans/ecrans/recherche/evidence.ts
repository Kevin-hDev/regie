// Où les mots cherchés se trouvent dans un texte, sans tenir compte des accents ni des majuscules.
import { pourChercher } from '../../textes/francais.ts';

export type Morceau = { texte: string; trouve: boolean };

export function morceaux(texte: string, recherche: string): Morceau[] {
	const lettres = [...texte.normalize('NFC')];
	// « œ » donne deux lettres, un accent isolé aucune : chacune garde le rang de celle dont elle vient.
	const simples = lettres.map((lettre) => (/\s/.test(lettre) ? ' ' : pourChercher(lettre)));
	const foin = simples.join('');
	const rangs = simples.flatMap((simple, rang) => Array<number>(simple.length).fill(rang));
	const phrase = pourChercher(recherche);
	const trouves = new Set<number>();
	for (const aiguille of foin.includes(phrase) ? [phrase] : phrase.split(' ')) {
		if (aiguille === '') continue;
		for (let ou = foin.indexOf(aiguille); ou !== -1; ou = foin.indexOf(aiguille, ou + aiguille.length)) {
			for (const rang of rangs.slice(ou, ou + aiguille.length)) trouves.add(rang);
		}
	}
	const rendus: Morceau[] = [];
	lettres.forEach((lettre, rang) => {
		const trouve = trouves.has(rang);
		const dernier = rendus.at(-1);
		if (dernier?.trouve === trouve) dernier.texte += lettre;
		else rendus.push({ texte: lettre, trouve });
	});
	return rendus;
}
