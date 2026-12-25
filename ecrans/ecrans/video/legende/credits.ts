// Les crédits de la musique, ajoutés au bas d'une légende sans jamais y être deux fois.
const ligne = (texte: string) => texte.trim().replace(/\s+/g, ' ');

export function ajouterCredits(texte: string, credits: string[]): string {
	const lignes = new Set(texte.split('\n').map(ligne));
	const manquants = [...new Set(credits.flatMap((credit) => credit.split('\n')).map(ligne))].filter((credit) => credit !== '' && !lignes.has(credit));
	if (manquants.length === 0) return texte;
	const debut = texte.trimEnd();
	// Un crédit de plus se range sous ceux qui y sont déjà.
	const aLaSuite = credits.some((credit) => debut.endsWith(credit.trim()));
	return `${debut}${debut === '' ? '' : aLaSuite ? '\n' : '\n\n'}${manquants.join('\n')}`;
}
