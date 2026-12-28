// Une vidéo sous contrôle, fictive. Le moteur joué retient les réponses et la destination, et rend le contrôle comme le vrai.
import type { Page } from '@playwright/test';
import type { Action } from '../ecrans/plateforme/contrat/Action.ts';
import type { Compte } from '../ecrans/plateforme/contrat/Compte.ts';
import type { Controle } from '../ecrans/plateforme/contrat/Controle.ts';
import type { ControleNote } from '../ecrans/plateforme/contrat/ControleNote.ts';
import type { Erreur } from '../ecrans/plateforme/contrat/Erreur.ts';
import type { Lecon } from '../ecrans/plateforme/contrat/Lecon.ts';
import type { PointControle } from '../ecrans/plateforme/contrat/PointControle.ts';
import { RESEAUX } from '../ecrans/plateforme/contrat/reseaux.ts';
import type { Reseau } from '../ecrans/plateforme/contrat/Reseau.ts';
import type { Sujet } from '../ecrans/plateforme/contrat/Sujet.ts';
import type { VideoDetail } from '../ecrans/plateforme/contrat/VideoDetail.ts';
import { demarrage } from './bancJoue.ts';
import { ATELIER, banc, detail, type Banc, type Forme } from './videoDonnees.ts';

const LIMITES = { taille: { largeur: 1080, hauteur: 1920 }, duree_min_s: 3, duree_max_s: 180, legende_max: 2200 };
export const compte = (id: string, nom: string, reseaux: Reseau[] = ['tiktok', 'instagram'], suite: Partial<Compte> = {}): Compte => ({ id, nom, reseaux: Object.fromEntries(reseaux.map((reseau) => [reseau, LIMITES])), autre: '', son: { lufs: -14, ecart: 1, crete_max_db: -1 }, fige_s: 1.5, heure: null, ...suite });
export const CUISINE = compte('c', 'Cuisine du soir');
const PAS_MESURE: PointControle['constats'] = [{ type: 'pas_mesure' }];
/** `pour` : rien ne se décide sur ce qui n'est pas mesuré. */
export const point = (sujet: Sujet | Exclude<Sujet['type'], 'lecon'>, etat: PointControle['etat'], constats: PointControle['constats'] = [], suite: Partial<PointControle> = {}): PointControle => ({ sujet: typeof sujet === 'string' ? { type: sujet } : sujet, etat, constats, decision: null, pour: constats.some(({ type }) => type === 'pas_mesure') ? null : 'x', lecons: [], ...suite });
export const lecon = (id: string, phrase: string, suite: Partial<Lecon['consigne']> = {}): Lecon => ({ id, consigne: { phrase, exemple: null, verification: { type: 'a_regarder' }, compte: null, au_repos: false, ...suite }, creee_le: '2026-03-04T10:20:00Z' });

/** L'ordre du moteur. Les images arrêtées, les crédits et les erreurs n'y sont que si quelque chose les demande. */
const ORDRE: Sujet['type'][] = ['compte', 'fichier', 'format', 'duree', 'volume', 'figes', 'couverture', 'legende', 'musique', 'credits', 'zones', 'retours', 'lecon'];
const BONS = (['compte', 'fichier', 'format', 'duree', 'volume', 'couverture', 'legende', 'musique', 'zones', 'retours'] as const).map((sujet) => point(sujet, 'bon'));
/** Les points tous bons, sauf ceux donnés. */
export const avec = (...autres: PointControle[]): PointControle[] => ORDRE.flatMap((type) => {
	const de = ({ sujet }: PointControle) => sujet.type === type;
	return autres.some(de) ? autres.filter(de) : BONS.filter(de);
});

const memeSujet = (un: Sujet, autre: Sujet) => JSON.stringify(un) === JSON.stringify(autre);
const aDesZones = (reseau: Reseau) => RESEAUX.some((connu) => connu.reseau === reseau && connu.zones.length > 0);
const touche = ({ sujet, constats }: PointControle, reseau: Reseau) => (sujet.type === 'zones' ? aDesZones(reseau) : constats.some((un) => !('reseau' in un) || un.reseau === reseau));

/** Ce que le moteur rend de ces points (`crates/commandes/src/controle/mod.rs`) : ceux qui se contrôlent ici, ce qui n'est pas mesuré, et ce qui reste à chaque réseau. */
function rendre(points: PointControle[], comptes: Compte[], { compte: note, sans }: ControleNote, { analyse, figes }: Pick<Controle, 'analyse' | 'figes'>): Controle {
	const choisi = comptes.find(({ id }) => id === note) ?? (comptes.length === 1 ? comptes[0] : null);
	const vises = (Object.keys(choisi?.reseaux ?? {}) as Reseau[]).filter((reseau) => !sans.includes(reseau));
	const la = points.some(({ sujet, etat }) => sujet.type === 'fichier' && etat === 'bon');
	const rendus = points.flatMap((un): PointControle[] => {
		const { type } = un.sujet;
		if (type === 'compte') return [vises.length > 0 ? un : point(type, 'a_regler', [{ type: choisi ? 'sans_reseau' : comptes.length === 0 ? 'sans_compte' : 'compte_a_choisir' }])];
		if (!la && ['format', 'duree', 'volume', 'figes', 'zones', 'lecon'].includes(type)) return [];
		if (vises.length === 0 && ['format', 'duree', 'legende', 'credits'].includes(type) || type === 'zones' && !vises.some(aDesZones)) return [];
		if (analyse !== 'faite' && (type === 'volume' || type === 'figes')) return [point(type, 'pas_verifie', PAS_MESURE, { lecons: un.lecons })];
		const constats = un.constats.filter((constat) => !('reseau' in constat) || vises.includes(constat.reseau));
		return [constats.length === un.constats.length ? un : { ...un, constats, etat: constats.length > 0 ? un.etat : 'bon' }];
	});
	const ouverts = rendus.filter(({ etat }) => etat === 'a_regler' || etat === 'pas_verifie');
	return { compte: choisi?.id ?? null, reseaux: vises.map((reseau) => ({ reseau, restent: ouverts.filter((un) => touche(un, reseau)).length })), restent: ouverts.length, points: rendus, analyse: la ? analyse : 'sans_objet', figes };
}

type Options = {
	points?: PointControle[]; controle?: Partial<Pick<Controle, 'analyse' | 'figes'>>; comptes?: Compte[]; lecons?: Lecon[]; forme?: Forme; onglet?: string; manque?: boolean;
	regler?: (etat: VideoDetail) => void; reponses?: Parameters<typeof banc>[1]; refus?: { [T in Action['type']]?: Erreur };
};
/** `etat` : la vidéo telle que la prochaine lecture la rendra. Son contrôle se recompte à chaque lecture. */
export type Controlee = Banc & { etat: VideoDetail; dire: () => Promise<void>; envois: <T extends Action['type']>(type: T) => Extract<Action, { type: T }>[] };

export async function controlee(page: Page, { points = avec(), controle = {}, comptes = [CUISINE], lecons = [], forme, onglet = 'controle', manque = false, regler, reponses = {}, refus = {} }: Options = {}): Promise<Controlee> {
	const etat = detail(forme);
	if (!manque) etat.vue.manque = [];
	let tenus = points;
	etat.controle = rendre(tenus, comptes, etat.fiche.controle, { analyse: 'faite', figes: [], ...controle });
	regler?.(etat);
	const lire = () => {
		if (etat.controle) etat.controle = rendre(tenus, comptes, etat.fiche.controle, etat.controle);
		return etat;
	};
	let actions = 0;
	let dire = async () => {};
	const change = (faire: (action: never) => void) => (action: unknown) => {
		faire(action as never);
		etat.fiche.revision += 1;
		actions += 1;
		void dire();
		return { action: `a${actions}` };
	};
	const joue = await banc(page, {
		demarrage: demarrage({ ...ATELIER, fiche: { ...ATELIER.fiche, comptes, lecons } }), video: lire, videos: [etat.vue],
		juger: change(({ sujet, verdict, pour, raison }: Extract<Action, { type: 'juger' }>) => {
			const decision = verdict && { sujet, verdict, pour: pour!, raison, le: '2026-03-04T10:20:00Z' };
			tenus = tenus.map((un) => {
				if (!memeSujet(un.sujet, sujet)) return un;
				const trouve = points.find((avant) => memeSujet(avant.sujet, sujet))!;
				if (verdict === null) return { ...trouve, decision: null };
				return { ...trouve, decision, etat: ({ bon: 'bon', present: 'a_regler', ecarte: 'ecarte' } as const)[verdict], constats: verdict === 'bon' ? [] : verdict === 'present' ? [{ type: 'present' }] : trouve.constats };
			});
		}),
		vouloir: change(({ passage, voulu }: Extract<Action, { type: 'vouloir' }>) => { etat.controle!.figes = etat.controle!.figes.map((un) => (un.debut_s === passage.debut_s ? { ...un, voulu } : un)); }),
		destiner: change(({ compte: pour, sans }: Extract<Action, { type: 'destiner' }>) => { etat.fiche.controle = { ...etat.fiche.controle, compte: pour, sans }; }),
		...reponses,
	}, refus);
	dire = () => joue.annoncer({ type: 'videos', videos: ['v1'] });
	await page.goto(`/#/video/v1${onglet === '' ? '' : `?onglet=${onglet}`}`);
	return { ...joue, etat, dire, envois: (type) => joue.demandes.filter((une) => une.type === type) as never };
}

export const pointDe = (page: Page, nom: string) => page.locator('.points > li', { hasText: nom });
