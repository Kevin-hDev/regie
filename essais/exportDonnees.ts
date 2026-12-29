// Un montage prêt à exporter devant un moteur joué : la feuille, le bouton, et les états d'un export à annoncer.
import type { Page } from '@playwright/test';
import type { Action } from '../ecrans/plateforme/contrat/Action.ts';
import type { EtatTravail } from '../ecrans/plateforme/contrat/EtatTravail.ts';
import type { MontageVu } from '../ecrans/plateforme/contrat/MontageVu.ts';
import type { Travail } from '../ecrans/plateforme/contrat/Travail.ts';
import { expect } from './page.ts';
import { montagePlein, ouvrirPlein } from './montagePlein.ts';
import { FAIT } from './videoDonnees.ts';

export const travailExport = (etat: EtatTravail, id = 'x1'): Travail => ({ id, genre: 'export', video: 'v1', etat });
export const enCours = (part: number, id?: string): Travail => travailExport({ type: 'en_cours', part }, id);
export const FINI: EtatTravail = { type: 'fini', adresse: null };

export const feuille = (page: Page) => page.getByRole('dialog', { name: 'Exporter', exact: true });
/** Le même, qu'il lance ou qu'il arrête. */
export const bouton = (page: Page) => page.locator('button.exporter');
export const avis = (page: Page) => page.locator('.avis');

/** Ce dont la feuille prévient : les bruitages coupés, et la dernière voix qui finit après l'image. */
export const quiPrevient = (vu: MontageVu): MontageVu => ({ ...vu, montage: { ...vu.montage, pistes: vu.montage.pistes.map((une) => ({
	...une, coupee: une.sorte === 'bruitage',
	parties: une.parties.map((partie, rang) => (une.sorte === 'voix' && rang === une.parties.length - 1 ? { ...partie, debut_s: 23 } : partie)),
})) } });

export async function ouvrirAExporter(page: Page, vu: MontageVu = montagePlein(), reponses: Parameters<typeof ouvrirPlein>[2] = {}) {
	// La page demande à dessiner tout export qui tourne : ici, le moteur n'a rien à lui donner.
	const joue = await ouvrirPlein(page, vu, { commencer_export: () => null, exporter_montage: travailExport({ type: 'en_attente' }), arreter_travail: null, classer: FAIT, ...reponses });
	// Une annonce partie avant la première lecture se perdrait : le moteur joué rend toujours la même liste.
	await expect(bouton(page)).toBeVisible();
	return {
		...joue,
		envois: <T extends Action['type']>(type: T) => joue.demandes.filter((une): une is Extract<Action, { type: T }> => une.type === type),
		dire: (travail: Travail) => joue.annoncer({ type: 'travail', travail }),
	};
}
