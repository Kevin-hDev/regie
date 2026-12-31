// Des sons inventés, trouvés dans des dossiers, un moteur joué qui les prend, et où ils se voient à l'écran.
import type { Page } from '@playwright/test';
import type { Action } from '../ecrans/plateforme/contrat/Action.ts';
import type { ElementVu } from '../ecrans/plateforme/contrat/ElementVu.ts';
import type { Rayon } from '../ecrans/plateforme/contrat/Rayon.ts';
import type { SonTrouve } from '../ecrans/plateforme/contrat/SonTrouve.ts';
import { fiche } from './bibliothequeDonnees.ts';

const mesures = (duree_s: number) => ({ duree_s, largeur: null, hauteur: null, images_par_s: null, codec_video: null, codec_son: 'opus' });
export const son = (titre: string, rayon: Rayon = 'musique', suite: Partial<SonTrouve> = {}): SonTrouve => ({ source: 's', chemin: `${titre}.wav`, titre, dossier: 'Sons de jardin', rayon, octets: 1000, mesures: mesures(75), adresse: `m/son.webm?${encodeURIComponent(titre)}`, ...suite });

export const SONS = () => [son('Pluie sur la serre'), son('Râteau lent'), son('Sécateur', 'bruitage'), son('Message du matin', 'voix'), son('Resté au loin', 'musique', { adresse: null, mesures: null })];
export const gouttes = (nombre: number) => Array.from({ length: nombre }, (_, rang) => son(`Goutte ${rang}`));

export const section = (page: Page) => page.getByRole('region', { name: 'Dans tes dossiers' });
/** Les lignes dessinées : d'une longue liste, seulement celles en vue. */
export const trouves = (page: Page) => section(page).getByRole('listitem');
/** Ce qui s'entend, par le titre mis dans l'adresse. */
export const joues = (page: Page) => page.evaluate(() => [...document.querySelectorAll('audio')].filter(({ paused }) => !paused).map(({ src }) => decodeURIComponent(src.split('?')[1])));

/** Ce que les dossiers contiennent encore, page par page de 200, et ce que la bibliothèque a reçu. */
export function dossiers(trouves: SonTrouve[], bibliotheque: ElementVu[] = []) {
	const restants = [...trouves];
	const elements = [...bibliotheque];
	const retires: SonTrouve[] = [];
	return {
		reponses: {
			bibliotheque: () => elements,
			element: ({ element }: Extract<Action, { type: 'element' }>) => fiche(elements.find(({ id }) => id === element)!),
			sons_trouves: ({ rayon, recherche, depuis }: Extract<Action, { type: 'sons_trouves' }>) => {
				const voulus = restants.filter((un) => (rayon === null || un.rayon === rayon) && un.titre.toLowerCase().includes(recherche.toLowerCase()));
				return { sons: voulus.slice(depuis, depuis + 200), total: voulus.length, tronque: false, en_lecture: false, retires: retires.length > 0 ? [{ source: 's', nom: 'Sons de jardin', sons: retires.length }] : [] };
			},
			retirer_sons_trouves: ({ sons }: Extract<Action, { type: 'retirer_sons_trouves' }>) => {
				const vise = ({ chemin }: SonTrouve) => sons.some((un) => chemin === un.chemin || chemin.startsWith(`${un.chemin}/`));
				retires.push(...restants.filter(vise));
				restants.splice(0, restants.length, ...restants.filter((un) => !vise(un)));
				return { action: 'r1' };
			},
			rendre_sons_trouves: () => {
				restants.push(...retires.splice(0));
				return { action: 'r2' };
			},
			prendre_sons: ({ rayon, sons }: Extract<Action, { type: 'prendre_sons' }>) => {
				const pris = restants.splice(restants.findIndex(({ chemin }) => chemin === sons[0].chemin), 1)[0];
				const id = `pris-${elements.length}`;
				elements.push({ id, rayon, titre: pris.titre, auteur: '', etiquettes: [], licence: null, mesures: pris.mesures, adresse: pris.adresse, vignette: null, alertes: [], videos: 0, cree_le: '2026-12-20T10:00:00Z' });
				return { action: 'a1', ajoutes: [id], deja_la: [], refuses: [] };
			},
		},
	};
}
