// Une vidéo sous contrôle, fictive. Le moteur joué retient les réponses et la destination, recompte ce qui reste, et l'annonce.
import type { Page } from '@playwright/test';
import type { Action } from '../ecrans/plateforme/contrat/Action.ts';
import type { Compte } from '../ecrans/plateforme/contrat/Compte.ts';
import type { Controle } from '../ecrans/plateforme/contrat/Controle.ts';
import type { Erreur } from '../ecrans/plateforme/contrat/Erreur.ts';
import type { Lecon } from '../ecrans/plateforme/contrat/Lecon.ts';
import type { PointControle } from '../ecrans/plateforme/contrat/PointControle.ts';
import type { Reseau } from '../ecrans/plateforme/contrat/Reseau.ts';
import type { Sujet } from '../ecrans/plateforme/contrat/Sujet.ts';
import type { VideoDetail } from '../ecrans/plateforme/contrat/VideoDetail.ts';
import { demarrage } from './bancJoue.ts';
import { ATELIER, banc, detail, type Banc, type Forme } from './videoDonnees.ts';

const LIMITES = { taille: { largeur: 1080, hauteur: 1920 }, duree_min_s: 3, duree_max_s: 180, legende_max: 2200 };
export const compte = (id: string, nom: string, reseaux: Reseau[] = ['tiktok', 'instagram'], suite: Partial<Compte> = {}): Compte => ({ id, nom, reseaux: Object.fromEntries(reseaux.map((reseau) => [reseau, LIMITES])), autre: '', son: { lufs: -14, ecart: 1, crete_max_db: -1 }, fige_s: 1.5, ...suite });
export const CUISINE = compte('c', 'Cuisine du soir');
export const point = (sujet: Sujet | Exclude<Sujet['type'], 'lecon'>, etat: PointControle['etat'], constats: PointControle['constats'] = [], suite: Partial<PointControle> = {}): PointControle => ({ sujet: typeof sujet === 'string' ? { type: sujet } : sujet, etat, constats, decision: null, lecons: [], ...suite });
export const lecon = (id: string, phrase: string, suite: Partial<Lecon['consigne']> = {}): Lecon => ({ id, consigne: { phrase, exemple: null, verification: { type: 'a_regarder' }, compte: null, au_repos: false, ...suite }, creee_le: '2026-03-04T10:20:00Z' });

export const BONS = (['compte', 'fichier', 'format', 'duree', 'volume', 'couverture', 'legende', 'musique', 'credits', 'zones', 'retours'] as const).map((sujet) => point(sujet, 'bon'));
/** Les points tous bons, sauf ceux donnés. */
export const avec = (...autres: PointControle[]): PointControle[] => [...BONS.map((bon) => autres.find(({ sujet }) => sujet.type === bon.sujet.type) ?? bon), ...autres.filter(({ sujet }) => !BONS.some((bon) => bon.sujet.type === sujet.type))];

const memeSujet = (un: Sujet, autre: Sujet) => JSON.stringify(un) === JSON.stringify(autre);
const ouverts = (points: PointControle[]) => points.filter(({ etat }) => etat === 'a_regler' || etat === 'pas_verifie').length;

type Options = {
	points?: PointControle[]; controle?: Partial<Controle> | null; comptes?: Compte[]; lecons?: Lecon[]; forme?: Forme; onglet?: string; manque?: boolean;
	regler?: (etat: VideoDetail) => void; reponses?: Parameters<typeof banc>[1]; refus?: { [T in Action['type']]?: Erreur };
};
export type Controlee = Banc & { etat: VideoDetail; dire: () => Promise<void>; envois: <T extends Action['type']>(type: T) => Extract<Action, { type: T }>[] };

export async function controlee(page: Page, { points = avec(), controle = {}, comptes = [CUISINE], lecons = [], forme, onglet = 'controle', manque = false, regler, reponses = {}, refus = {} }: Options = {}): Promise<Controlee> {
	const etat = detail(forme);
	if (!manque) etat.vue.manque = [];
	const vises = Object.keys(comptes[0]?.reseaux ?? {}) as Reseau[];
	etat.controle = controle && { compte: comptes.length === 1 ? comptes[0].id : null, reseaux: vises.map((reseau) => ({ reseau, restent: ouverts(points) })), restent: ouverts(points), points, analyse: 'faite', figes: [], ...controle };
	regler?.(etat);
	const depart = structuredClone(etat.controle?.points ?? []);
	let actions = 0;
	let dire = async () => {};
	const change = (faire: (action: never, tenu: Controle) => void) => (action: unknown) => {
		faire(action as never, etat.controle!);
		etat.controle!.restent = ouverts(etat.controle!.points);
		for (const vise of etat.controle!.reseaux) vise.restent = etat.controle!.restent;
		etat.fiche.revision += 1;
		actions += 1;
		void dire();
		return { action: `a${actions}` };
	};
	const joue = await banc(page, {
		demarrage: demarrage({ ...ATELIER, fiche: { ...ATELIER.fiche, comptes, lecons } }), video: () => etat, videos: [etat.vue],
		juger: change(({ sujet, verdict, raison }: Extract<Action, { type: 'juger' }>, tenu) => {
			const d = depart.find((un) => memeSujet(un.sujet, sujet))!;
			const decision = verdict && { sujet, verdict, pour: 'x', raison, le: '2026-03-04T10:20:00Z' };
			const juge: PointControle = verdict === null ? { ...d, decision: null } : { ...d, decision, etat: ({ bon: 'bon', present: 'a_regler', ecarte: 'ecarte' } as const)[verdict], constats: verdict === 'bon' ? [] : verdict === 'present' ? [{ type: 'present' }] : d.constats };
			tenu.points = tenu.points.map((un) => (memeSujet(un.sujet, sujet) ? juge : un));
		}),
		vouloir: change(({ passage, voulu }: Extract<Action, { type: 'vouloir' }>, tenu) => { tenu.figes = tenu.figes.map((un) => (un.debut_s === passage.debut_s ? { ...un, voulu } : un)); }),
		destiner: change(({ compte: pour, sans }: Extract<Action, { type: 'destiner' }>, tenu) => {
			etat.fiche.controle = { ...etat.fiche.controle, compte: pour, sans };
			const choisi = comptes.find(({ id }) => id === pour) ?? (comptes.length === 1 ? comptes[0] : null);
			tenu.compte = choisi?.id ?? null;
			tenu.reseaux = (Object.keys(choisi?.reseaux ?? {}) as Reseau[]).filter((reseau) => !sans.includes(reseau)).map((reseau) => ({ reseau, restent: 0 }));
			if (choisi) tenu.points = tenu.points.map((un) => (un.sujet.type === 'compte' ? point('compte', tenu.reseaux.length > 0 ? 'bon' : 'a_regler', tenu.reseaux.length > 0 ? [] : [{ type: 'sans_reseau' }]) : un));
		}),
		...reponses,
	}, refus);
	dire = () => joue.annoncer({ type: 'videos', videos: ['v1'] });
	await page.goto(`/#/video/v1${onglet === '' ? '' : `?onglet=${onglet}`}`);
	return { ...joue, etat, dire, envois: (type) => joue.demandes.filter((une) => une.type === type) as never };
}

export const pointDe = (page: Page, nom: string) => page.locator('.points > li', { hasText: nom });
