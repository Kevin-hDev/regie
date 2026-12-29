// Où un texte passe à la ligne : aux espaces, et au caractère pour le chinois ou pour un mot plus long que la ligne.

/** Les places dans le texte, sans les espaces du bout. */
export type Ligne = { debut: number; fin: number };

const CHINOIS = '\\p{Script=Han}\\p{Script=Hiragana}\\p{Script=Katakana}';
const OUVRE = '(«“‘（「『【《〈';
const FERME = '、。，．！？；：）」』】》〉';
const COUPURE = new RegExp([
	// Une espace devant « ? ! : ; » ou après un guillemet ouvrant ne quitte pas son mot : c'est la règle en français.
	'(?<=[^«\\s][ \\t]+)(?![ \\t?!:;»])',
	`(?<=[${CHINOIS}${FERME}])(?![${FERME}….,!?;:)»\\s])`,
	`(?<=[^\\s${OUVRE}])(?=[${CHINOIS}（「『【《〈])`,
].join('|'), 'gu');
const caracteres = new Intl.Segmenter(undefined, { granularity: 'grapheme' });

/** Ce qu'une ligne ne coupe pas, sauf s'il est plus long qu'elle : un mot, ou un seul signe du chinois. */
export const insecables = (texte: string): string[] => texte.split('\n').flatMap((paragraphe) => paragraphe.split(COUPURE)).map((un) => un.trimEnd());

export function enLignes(texte: string, tient: (morceau: string) => boolean): Ligne[] {
	const lignes: Ligne[] = [];
	let ici = 0;
	for (const paragraphe of texte.split('\n')) {
		lignes.push(...duParagraphe(paragraphe, tient).map(({ debut, fin }) => ({ debut: ici + debut, fin: ici + fin })));
		ici += paragraphe.length + 1;
	}
	return lignes;
}

function duParagraphe(texte: string, tient: (morceau: string) => boolean): Ligne[] {
	const lignes: Ligne[] = [];
	let debut = 0;
	const loge = (fin: number) => tient(texte.slice(debut, fin).trimEnd());
	const passer = (fin: number) => {
		lignes.push({ debut, fin: debut + texte.slice(debut, fin).trimEnd().length });
		debut = fin;
	};
	let avant = 0;
	for (const place of [...Array.from(texte.matchAll(COUPURE), ({ index }) => index), texte.length]) {
		if (!loge(place) && avant > debut) passer(avant);
		if (!loge(place)) for (const { index, segment } of caracteres.segment(texte.slice(avant, place))) {
			const signe = avant + index;
			if (signe > debut && !loge(signe + segment.length)) passer(signe);
		}
		avant = place;
	}
	passer(texte.length);
	return lignes;
}
