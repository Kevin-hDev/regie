// De quoi peupler la page « Automations » : deux que Régie a lues dans Fewchat, une notée par l'IA. Tout y est inventé.
import type { Page } from '@playwright/test';
import type { Erreur } from '../ecrans/plateforme/contrat/Erreur.ts';
import type { AutomationsVues } from '../ecrans/plateforme/contrat/AutomationsVues.ts';
import type { AutomationVue } from '../ecrans/plateforme/contrat/AutomationVue.ts';
import type { ContenuAutomation } from '../ecrans/plateforme/contrat/ContenuAutomation.ts';
import type { FewchatVu } from '../ecrans/plateforme/contrat/FewchatVu.ts';
import type { Travail } from '../ecrans/plateforme/contrat/Travail.ts';
import { banc as bancVideo, type Banc } from './videoDonnees.ts';

const contenu = (nom: string, mots: string[], reste: Partial<ContenuAutomation> = {}): ContenuAutomation => ({
	nom, outil: 'Fewchat', etat: 'en_service', declencheurs: [{ genre: 'commentaire', mots }], compte: '', abonnes_seulement: null,
	reponses: [], messages: [], publication: '', lien: '', video: null, creee_le: null, envoyes: null, clics: null, ...reste,
});
export const IL_Y_A = (minutes: number) => new Date(Date.now() - minutes * 60_000).toISOString();
export const LUES: AutomationVue[] = [
	{ cle: 'fewchat-7', origine: { type: 'fewchat', page: 'https://fewchat.exemple.test/admin/flows/7', le: IL_Y_A(20) }, contenu: contenu('Recette du pain', ['pain', 'recette'], {
		compte: 'la.cuisine.simple', abonnes_seulement: true, reponses: ["C'est envoyé, regarde tes messages.", 'Je viens de te l’envoyer.'], publication: 'Le pain sans pétrir', lien: 'https://www.instagram.com/p/exemple/',
		messages: [{ texte: 'Salut ! Tu veux la recette du pain sans pétrir ?', boutons: [{ texte: 'Oui, envoie', lien: '' }], quand: '' }, { texte: 'La voici, bonne fournée.', boutons: [{ texte: 'Voir la recette', lien: 'https://exemple.test/recettes/pain-sans-petrir' }], quand: 'Après « Oui, envoie »' }],
		creee_le: '2026-05-14', envoyes: 1284, clics: 912 }) },
	{ cle: 'fewchat-9', origine: { type: 'fewchat', page: 'https://fewchat.exemple.test/admin/flows/9', le: IL_Y_A(20) }, contenu: contenu('Liste des outils', ['outils'], { creee_le: '2026-06-02', envoyes: 0 }) },
];
export const NOTEE: AutomationVue = { cle: 'a1', origine: { type: 'notee', automation: 'a1', le: IL_Y_A(60 * 24 * 3), disparue: false }, contenu: contenu('Premier message de bienvenue aux nouveaux abonnés', [], { outil: 'ManyChat', etat: 'coupee', declencheurs: [{ genre: 'bienvenue', mots: [] }] }) };

const PAS_CONNECTE: FewchatVu = { possible: true, adresse: null, connexion: null, lu_le: null };
export const CONNECTE: FewchatVu = { possible: true, adresse: 'https://fewchat.exemple.test', connexion: { type: 'mot_de_passe' }, lu_le: IL_Y_A(20) };

/** `instagram` : jusqu'à quand vaut la connexion donnée par la fenêtre ; null, la personne la ferme. */
type Options = { instagram?: string | null; liste?: AutomationVue[]; fewchat?: FewchatVu; travaux?: Travail[]; refus?: { connecter_fewchat?: Erreur; lire_fewchat?: Erreur; automations?: Erreur } };
/** Un moteur qui se souvient : connecter, oublier et retirer changent ce que la page relit, et l'annoncent. */
export async function banc(page: Page, { liste = [], fewchat = PAS_CONNECTE, travaux = [], refus = {}, instagram = null }: Options = {}): Promise<Banc> {
	let vues: AutomationsVues = { liste, fewchat };
	const change = <R>(neuves: AutomationsVues, rendu: R): R => { vues = neuves; void joue.annoncer({ type: 'automations' }); return rendu; };
	const lues = (neuves: AutomationsVues) => change(neuves, neuves);
	const joue = await bancVideo(page, {
		travaux, automations: () => vues,
		connecter_fewchat: () => lues({ liste: [...LUES, ...vues.liste], fewchat: CONNECTE }),
		lire_fewchat: () => lues({ ...vues, fewchat: { ...vues.fewchat, lu_le: IL_Y_A(0) } }),
		oublier_fewchat: () => lues({ liste: vues.liste.filter(({ origine }) => origine.type === 'notee'), fewchat: PAS_CONNECTE }),
		retirer_automations: ({ automations }: { automations: string[] }) => change({ ...vues, liste: vues.liste.filter(({ cle }) => !automations.includes(cle)) }, { action: 'h1' }),
	}, refus);
	await page.route('**/instagram', (route) => route.fulfill({ json: instagram === null ? null : lues({ liste: [...LUES, ...vues.liste], fewchat: { ...CONNECTE, connexion: { type: 'instagram', jusqu_au: instagram } } }) }));
	await page.goto('/#/automations');
	return joue;
}
