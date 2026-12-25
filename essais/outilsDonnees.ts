// Des fichiers, des fabrications et des envois fictifs, pour les trois écrans d'outils au banc joué.
import type { Page } from '@playwright/test';
import type { EnvoiVu } from '../ecrans/plateforme/contrat/EnvoiVu.ts';
import type { FichierExamine } from '../ecrans/plateforme/contrat/FichierExamine.ts';
import type { Outil } from '../ecrans/plateforme/contrat/Outil.ts';
import type { Transformation } from '../ecrans/plateforme/contrat/Transformation.ts';
import type { EtatTravail } from '../ecrans/plateforme/contrat/EtatTravail.ts';
import { annonces } from './donneesEcrans.ts';

const poids = { leger: 40_000_000, moyen: 20_000_000, fort: 12_000_000, minimum: 2_050_000 };
export const examine = (nom: string, suite: Partial<FichierExamine> = {}): FichierExamine =>
	({ nom, genre: 'video', octets: 84_000_000, duree_s: 42, largeur: 1920, hauteur: 1080, son: true, affiche: 'affiche-1', poids, ...suite });
export const FICHIERS: Record<string, FichierExamine> = {
	'/Rushs/plan large.mp4': examine('plan large.mp4'),
	'/Rushs/voix.wav': examine('voix.wav', { genre: 'son', octets: 9_000_000, largeur: null, hauteur: null, affiche: null, poids: { leger: 3_000_000, moyen: 2_000_000, fort: null, minimum: 500_000 } }),
	'/Rushs/photo.jpg': examine('photo.jpg', { genre: 'image', duree_s: null, son: false, poids: null, affiche: 'affiche-2' }),
};
export const examiner = ({ fichier }: { fichier: { lieu?: string; travail?: string } }) => FICHIERS[fichier.lieu ?? ''] ?? examine(`fabriqué ${fichier.travail}.mp4`);

export const transformation = (id: string, etat: EtatTravail, suite: Partial<Transformation> = {}): Transformation => ({
	travail: { id, genre: 'transformation', video: null, etat }, fichier: { type: 'lieu', lieu: '/Rushs/plan large.mp4' }, nom: 'plan large.mp4', octets: 84_000_000,
	outil: { type: 'alleger', comment: { type: 'leger' } } satisfies Outil, ouvrage: null, ...suite,
});

export const envoiVu = (suite: Partial<EnvoiVu> = {}): EnvoiVu => ({
	adresse: 'http://192.168.1.20:52345/e/abcdef', code: ['101', '010', '111'], ferme_le: new Date(Date.now() + 9 * 60_000 + 30_000).toISOString(), fichiers: ['montage.mp4'], legende: false, ouvert: false, joignable: true, ...suite,
});

/** Des fichiers déposés, au prochain retour du flux d'annonces. */
export async function deposer(page: Page): Promise<(lieux: string[]) => void> {
	const attente: string[][] = [];
	await annonces(page, () => attente.splice(0).map((donnees) => ({ nom: 'depot', donnees })));
	return (lieux) => { attente.push(lieux); };
}
