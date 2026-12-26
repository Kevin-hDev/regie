// De quoi essayer Metricool sans lui : des publications inventées, et un moteur qui se souvient de ce qu'on lui répond.
import type { Page } from '@playwright/test';
import type { Action } from '../ecrans/plateforme/contrat/Action.ts';
import type { Erreur } from '../ecrans/plateforme/contrat/Erreur.ts';
import type { MetricoolVu } from '../ecrans/plateforme/contrat/MetricoolVu.ts';
import type { PublicationVue } from '../ecrans/plateforme/contrat/PublicationVue.ts';
import type { Travail } from '../ecrans/plateforme/contrat/Travail.ts';
import type { VideoVue } from '../ecrans/plateforme/contrat/VideoVue.ts';
import { lot } from './donneesEcrans.ts';
import { banc as bancVideo, type Banc } from './videoDonnees.ts';

export const IL_Y_A = (heures: number) => new Date(Date.now() - heures * 3_600_000).toISOString();
const EN_LIGNE = { etat: 'en_ligne' as const, chiffres: null };
const une = (publication: string, texte: string, reste: Partial<PublicationVue> = {}): PublicationVue => ({ publication, le: IL_Y_A(50), texte, reseaux: { instagram: { ...EN_LIGNE, lien: 'https://exemple.test/p/1' } }, video: null, ...reste });
export const PROPOSEE = une('p1', 'Trois nœuds pour ne plus jamais perdre ton bateau. #voile #astuce', { video: 'v2', reseaux: { instagram: { ...EN_LIGNE, lien: 'https://exemple.test/p/1' }, tiktok: { ...EN_LIGNE, lien: 'https://exemple.test/v/1' } } });
export const INCONNUE = une('p2', 'Un matin au marché, et toutes les couleurs qu’on oublie de regarder en passant trop vite devant les étals du bout de l’allée. Tu y vas à quelle heure, toi ?', { reseaux: { youtube: { ...EN_LIGNE, lien: 'https://exemple.test/y/2' } } });
export const PREVUE = une('p3', '', { le: IL_Y_A(-30), reseaux: { tiktok: { etat: 'programmee', lien: '', chiffres: null } } });
export const RATEE = une('p4', 'Accorder sa guitare à l’oreille', { video: 'v8', reseaux: { tiktok: { etat: 'echouee', lien: '', chiffres: null } } });
export const BEAUCOUP = Array.from({ length: 45 }, (_, rang) => une(`b${rang}`, `Ancienne publication numéro ${rang + 1}`));

export const PAS_CONNECTE: MetricoolVu = { possible: true, connecte: false, lu_le: null, a_relier: [], pas_parties: [], ecartees: 0 };
export const CONNECTE: MetricoolVu = { ...PAS_CONNECTE, connecte: true, lu_le: IL_Y_A(1) };

type Options = { metricool?: MetricoolVu; alire?: PublicationVue[]; videos?: VideoVue[]; travaux?: Travail[]; page?: string; refus?: { [T in Action['type']]?: Erreur } };
/** `alire` : ce que la prochaine lecture trouve. */
export async function banc(page: Page, { metricool = PAS_CONNECTE, alire = [], videos = lot(8), travaux = [], refus = {}, page: ou = 'calendrier' }: Options = {}): Promise<Banc> {
	let vu = metricool;
	const change = <R>(neuf: MetricoolVu, rendu: R): R => { vu = neuf; void joue.annoncer({ type: 'metricool' }); return rendu; };
	const connecte = (neuf: MetricoolVu) => change(neuf, neuf);
	const joue = await bancVideo(page, {
		videos, travaux, chiffres: [], metricool: () => vu,
		connecter_metricool: () => connecte({ ...CONNECTE, lu_le: null }),
		oublier_metricool: () => connecte(PAS_CONNECTE),
		lire_metricool: () => { const neuf = { ...vu, lu_le: IL_Y_A(0), a_relier: [...vu.a_relier, ...alire] }; return change(neuf, { metricool: neuf, videos: 3, action: 'h1' }); },
		relier_publications: ({ choix }: { choix: Record<string, string | null> }) => {
			const restent = ({ publication }: PublicationVue) => !(publication in choix);
			const neuf = { ...vu, a_relier: vu.a_relier.filter(restent), pas_parties: vu.pas_parties.filter(restent), ecartees: vu.ecartees + Object.values(choix).filter((un) => un === null).length };
			const videosChangees = Object.values(choix).filter((un) => un !== null).length;
			return change(neuf, { metricool: neuf, videos: videosChangees, action: videosChangees > 0 ? 'h2' : null });
		},
		revoir_publications: () => connecte({ ...vu, ecartees: 0, a_relier: [INCONNUE] }),
	}, refus);
	await page.goto(`/#/${ou}`);
	return joue;
}
