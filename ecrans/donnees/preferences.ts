// Ce que cet écran retient pour lui seul : largeur de la barre, zoom, tri, groupes repliés. Rien d'important n'y est gardé.
const CLE = 'regie-preferences';
const VERSION = 1;
/** Les clés naissent des écrans : au-delà, les plus anciennes partent. */
const MAX = 200;
export type Valeur = string | number | boolean | null;

function lireToutes(): Record<string, Valeur> {
	try {
		const lu: unknown = JSON.parse(localStorage.getItem(CLE) ?? 'null');
		const garde = lu as { version?: unknown; valeurs?: unknown } | null;
		if (garde?.version !== VERSION || typeof garde.valeurs !== 'object' || garde.valeurs === null) return {};
		return Object.fromEntries(Object.entries(garde.valeurs).filter(([, valeur]) => ['string', 'number', 'boolean'].includes(typeof valeur))) as Record<string, Valeur>;
	} catch (erreur) {
		// Mémoire du navigateur fermée ou abîmée : l'appli repart de ses réglages de départ.
		console.warn('Préférences illisibles', erreur);
		return {};
	}
}

export const lirePreference = (nom: string): Valeur | undefined => lireToutes()[nom];

/** Une saisie pas encore envoyée : fermer, changer d'écran ou un refus ne la perd pas. Ses champs restent à vérifier. */
export function lireSaisie(nom: string): Record<string, unknown> {
	const lu = lirePreference(nom);
	if (typeof lu !== 'string') return {};
	try {
		return { ...(JSON.parse(lu) as object | null) };
	} catch (erreur) {
		console.warn('Saisie illisible', nom, erreur);
		return {};
	}
}

export const noterSaisie = (nom: string, saisie: object | null): void => noterPreference(nom, saisie && JSON.stringify(saisie));

export function noterPreference(nom: string, valeur: Valeur): void {
	const valeurs = lireToutes();
	delete valeurs[nom];
	if (valeur !== null) valeurs[nom] = valeur;
	const gardees = Object.fromEntries(Object.entries(valeurs).slice(-MAX));
	try {
		localStorage.setItem(CLE, JSON.stringify({ version: VERSION, valeurs: gardees }));
	} catch (erreur) {
		console.warn('Préférence non gardée', nom, erreur);
	}
}
