// La langue de l'appli. Les phrases s'écrivent en français dans le code ; `ecrans/langue/<langue>.json` donne leur traduction.
import type { LangueAppli } from '../plateforme/contrat/LangueAppli.ts';

const LIEUX: Record<LangueAppli, string> = { fr: 'fr-FR', en: 'en-US', es: 'es-ES', it: 'it-IT', ru: 'ru-RU', 'zh-Hant': 'zh-TW' };

let courante: LangueAppli = 'fr';
let phrases: Record<string, string> = {};

/** Avant d'importer le moindre écran : leurs textes se lisent au chargement. Changer de langue recharge la fenêtre. */
export function parler(langue: LangueAppli, traduites: Record<string, string>): void {
	courante = langue;
	phrases = traduites;
}
export const langue = (): LangueAppli => courante;
/** Pour `Intl` : dates, nombres, ordre alphabétique. */
export const lieu = (): string => LIEUX[courante];
/** « , » ou « . », devant les décimales. */
export const virgule = (): string => (courante === 'en' || courante === 'zh-Hant' ? '.' : ',');

/** La même règle que `accorder` du moteur : une forme en chinois, trois en russe, deux ailleurs, où zéro n'est au singulier qu'en français. */
function rang(nombre: number): number {
	const entier = Math.abs(Math.trunc(nombre));
	switch (courante) {
		case 'zh-Hant': return 0;
		case 'ru': {
			const [dix, cent] = [entier % 10, entier % 100];
			if (dix === 1 && cent !== 11) return 0;
			return dix >= 2 && dix <= 4 && (cent < 12 || cent > 14) ? 1 : 2;
		}
		case 'fr': return entier < 2 ? 0 : 1;
		default: return entier === 1 ? 0 : 1;
	}
}

const sansPrecision = (cle: string): string => cle.split('¦')[0];
const ecrire = (valeur: unknown): string => (typeof valeur === 'number' ? valeur.toLocaleString(lieu()) : String(valeur));

/**
 * « dit('Annuler') », ou « dit`Version ${numero}` », dont la phrase est « Version {0} ».
 * Un mot s'accorde sur une valeur par « {0#vidéo|vidéos} ». Un texte sans traduction reste en français ; un essai les compte.
 * « En ligne¦pages » : le même mot français a deux traductions ; ce qui suit la barre ne sert qu'à les séparer.
 */
export function dit(phrase: string | TemplateStringsArray, ...valeurs: unknown[]): string {
	const cle = typeof phrase === 'string' ? phrase : phrase.reduce((debut, suite, rang) => `${debut}{${rang - 1}}${suite}`);
	const voulue = courante === 'fr' ? sansPrecision(cle) : (phrases[cle] ?? sansPrecision(cle));
	if (valeurs.length === 0) return voulue;
	return voulue.replace(/\{(\d+)(?:#([^}]*))?\}/g, (_, numero: string, formes?: string) => {
		const valeur = valeurs[Number(numero)];
		if (formes === undefined) return ecrire(valeur);
		const mots = formes.split('|');
		return mots[Math.min(rang(Number(valeur)), mots.length - 1)];
	});
}

/** Un texte que le moteur donne aux écrans, dans `contrat/licences.ts` ou `contrat/reseaux.ts` : `verifs/langues.mjs` le lit là-bas. */
export const ditDuMoteur = (phrase: string): string => dit(phrase);

/** Des phrases à la suite, sans celles qui n'ont pas lieu d'être. Le chinois ne met pas d'espace entre elles. */
export const enSuite = (...morceaux: (string | false | null | undefined)[]): string => morceaux.filter(Boolean).join(courante === 'zh-Hant' ? '' : ' ');
