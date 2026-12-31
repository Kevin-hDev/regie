// Les vidéos fictives de l'accueil, et son banc joué.
import type { Page } from '@playwright/test';
import type { Exigence } from '../ecrans/plateforme/contrat/Exigence.ts';
import type { VideoVue } from '../ecrans/plateforme/contrat/VideoVue.ts';
import { bancJoue, demarrage } from './bancJoue.ts';
import { affiches, atelier, lot, proposition, video } from './donneesEcrans.ts';

const manque = (...quoi: Exigence[]) => quoi.map((un) => ({ quoi: un, etape: 'finition', maintenant: true }));
export const A_FINIR = lot(24, { manque: manque('couverture', 'legende') });
export const FINIES = [video(30, { etape: { type: 'publiee' }, modifiee_le: '2026-06-02T08:00:00Z' }), video(31, { etape: { type: 'abandonnee' }, modifiee_le: '2026-06-03T08:00:00Z' })];
export const A_TRIER = [32, 33].map((rang) => video(rang, { etape: { type: 'a_trier' }, modifiee_le: '2026-06-04T08:00:00Z' }));
export const ABSENTE = { id: 't', nom: 'Vieux disque', decoupe: 'fichier' as const, lieu: null, presente: false, videos: 4, usage: 'videos' as const, sons: 0, nouvelles: { montre: 'Vidéos de Régie', choisi: false } };

export async function banc(page: Page, videos: VideoVue[], { complet = atelier(), fiches = {}, refus = {}, plus = {} }: { complet?: ReturnType<typeof atelier>; fiches?: object; refus?: Parameters<typeof bancJoue>[2]; plus?: Parameters<typeof bancJoue>[1] } = {}) {
	await affiches(page);
	await page.route('**/choisir', (route) => route.fulfill({ json: '/Films/Autres' }));
	const demandes = await bancJoue(page, { demarrage: { ...demarrage(complet), ...fiches }, videos, travaux: [], examiner_source: proposition(3), ajouter_source: { ajoutees: 3, retrouvees: 0, introuvables: 0, sources_absentes: 0 }, ...plus }, refus);
	await page.goto('/');
	return demandes;
}
