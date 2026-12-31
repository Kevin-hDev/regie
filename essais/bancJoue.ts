// Un banc joué par l'essai : des réponses fixes, à la forme du contrat. Il prouve l'écran, pas l'appli ; le vrai banc prouve les deux.
import type { Page } from '@playwright/test';
import type { Action } from '../ecrans/plateforme/contrat/Action.ts';
import type { Demarrage } from '../ecrans/plateforme/contrat/Demarrage.ts';
import type { Erreur } from '../ecrans/plateforme/contrat/Erreur.ts';
import type { Modele } from '../ecrans/plateforme/contrat/Modele.ts';
import type { ModeleVu } from '../ecrans/plateforme/contrat/ModeleVu.ts';
import type { OutilEcoute } from '../ecrans/plateforme/contrat/OutilEcoute.ts';
import type { Preferences } from '../ecrans/plateforme/contrat/Preferences.ts';
import type { PreferencesVues } from '../ecrans/plateforme/contrat/PreferencesVues.ts';

type Reponses = { [T in Action['type']]?: unknown };

const modele = (modele: Modele, nom: string, etapes: string[]): ModeleVu => ({ modele, liste: { id: modele, nom, etapes: etapes.map((nom, rang) => ({ id: `${modele}-${rang}`, nom, exigences: [] })) } });
const MODELES = [
	modele('video_courte', 'Vidéo courte', ['Idée', 'Script', 'Tournage et montage', 'Finition', 'Prête']),
	modele('video_longue', 'Vidéo longue', ['Idée', 'Script', 'Tournage', 'Montage', 'Finition', 'Prête']),
	modele('podcast', 'Podcast', ['Idée', 'Préparation', 'Enregistrement', 'Finition', 'Prête']),
	modele('vide', 'Vide', ['À finir', 'Prête']),
];

export const demarrage = (atelier: object | null) => ({ version_appli: '0.1.0', atelier, atelier_perdu: null, propose: 'p', modeles: MODELES, illisibles: [], conflits: [], exemple_garde: null, sauvegarde_ratee: null, retour_ia: null }) satisfies Omit<Demarrage, 'atelier'> & { atelier: object | null };

/** De quoi écouter les paroles, prêt : les Réglages le lisent toujours. */
export const OUTIL: OutilEcoute = { programme: true, telechargeable: true, modele: { nom: 'ggml-large-v3-turbo.bin', octets: 1_624_555_275, source: 'https://huggingface.co/ggerganov/whisper.cpp', licence: 'MIT', etat: { type: 'pret' } } };
export const PREFERENCES: Preferences = { notifier_questions: true, notifier_travaux: true, notifier_sorties: true, notifier_version: true, rester_ouverte: false, theme: 'sombre', premier_jour: 'selon_la_langue', format_heure: 'selon_la_langue', langue_parlee: null, sous_titres_caracteres: 42, cache_go: 5, sauvegardes_gardees: 7, refus_ia: [] };
export const VUES: PreferencesVues = { preferences: PREFERENCES, ordinateur: { au_demarrage: false, notifications: 'permises' } };
const TOUJOURS_LUS: Reponses = { langue: 'fr', preferences: VUES, sauvegardes: { sauvegardes: [], a_lieu: '/Documents/Sauvegardes' }, automations: { liste: [], fewchat: { possible: false, adresse: null, connexion: null, lu_le: null } }, bibliotheque: [], lire_polices: [], lire_bruitages_livres: [], sons_trouves: { sons: [], total: 0, tronque: false, en_lecture: false }, questions: [], historique: [], metricool: { possible: false, connecte: false, lu_le: null, a_relier: [], pas_parties: [], ecartees: 0 }, outil_ecoute: OUTIL, porte_ia: { ouverte: false, branchement: null, empechee: null, derniere_le: null }, version: { chercher: true, nouvelle: null, installable: false, depot: 'https://github.com/Kevin-hDev/regie', page: 'https://github.com/Kevin-hDev/regie/releases/latest' } };

/** Une réponse peut être une fonction de l'action ; `refus` donne l'erreur d'une action. Rend les demandes reçues, dans l'ordre. */
export async function bancJoue(page: Page, reponses: Reponses, refus: { [T in Action['type']]?: Erreur } = {}): Promise<Action[]> {
	const demandes: Action[] = [];
	await page.route('**/evenements', (route) => route.fulfill({ contentType: 'text/event-stream', body: 'retry: 600000\n\n' }));
	await page.route('**/agir', (route) => {
		const action = route.request().postDataJSON() as Action;
		// Demandées à chaque ouverture, avant tout écran.
		if (action.type !== 'langue' && action.type !== 'preferences') demandes.push(action);
		const erreur = refus[action.type];
		if (erreur) return route.fulfill({ status: 400, json: erreur });
		// L'accueil lit toujours la bibliothèque, et les Réglages le modèle, la porte des IA et la version : sans importance, sauf quand l'essai en donne un.
		const prevue = reponses[action.type] ?? TOUJOURS_LUS[action.type];
		return route.fulfill({ json: { type: action.type, donnees: typeof prevue === 'function' ? prevue(action) : prevue } });
	});
	return demandes;
}

/** Retient la première réponse à un type d'action jusqu'à l'appel de la fonction rendue. À poser après le banc. */
export async function retenir(page: Page, type: Action['type']): Promise<() => void> {
	let lacher = () => {};
	const attente = new Promise<void>((suite) => { lacher = suite; });
	let retenue = false;
	await page.route('**/agir', async (route) => {
		if (!retenue && (route.request().postDataJSON() as Action).type === type) {
			retenue = true;
			await attente;
		}
		return route.fallback();
	});
	return lacher;
}
