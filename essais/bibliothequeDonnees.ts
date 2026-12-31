// Une bibliothèque inventée, et un banc qui répond à chaque geste de l'écran.
import type { Page } from '@playwright/test';
import type { Action } from '../ecrans/plateforme/contrat/Action.ts';
import type { Alerte } from '../ecrans/plateforme/contrat/Alerte.ts';
import type { Element } from '../ecrans/plateforme/contrat/Element.ts';
import type { ElementDetail } from '../ecrans/plateforme/contrat/ElementDetail.ts';
import type { ElementVu } from '../ecrans/plateforme/contrat/ElementVu.ts';
import type { Erreur } from '../ecrans/plateforme/contrat/Erreur.ts';
import type { Licence } from '../ecrans/plateforme/contrat/Licence.ts';
import type { LicenceNotee } from '../ecrans/plateforme/contrat/LicenceNotee.ts';
import type { Rayon } from '../ecrans/plateforme/contrat/Rayon.ts';
import { credit } from './motsDuMoteur.ts';
import { banc, FAIT, type Banc } from './videoDonnees.ts';

const TITRES = ['Marée lente', 'Trois lampes', 'Le quai vide', 'Verre dépoli', 'Pas de neige', 'Second palier', 'Café froid', 'Ligne douze', 'Papier plié', 'Sous la verrière', 'Rue des tilleuls', 'Dernier wagon'];
const AUTEURS = ['Atelier Brume', 'Les Heures Claires', 'Studio Nord-Est', 'Trio Lavande'];
/** Des alertes que le moteur peut vraiment dire de cette licence, dans son ordre. */
const RISQUES: [Licence | null, ...Alerte[]][] = [
	['cc_by', { type: 'content_id' }], ['cc_by'], ['abonnement', { type: 'expire_bientot', le: '2027-01-06', jours: 12 }, { type: 'sans_preuve' }], ['cc_by', { type: 'credit_incomplet' }, { type: 'content_id' }, { type: 'reclamation_ouverte' }],
	['cc_by'], [null, { type: 'licence_a_completer' }], ['cc_by'], ['cc_by_nc', { type: 'non_commercial' }],
];
const CODES: Partial<Record<Licence, string>> = { cc_by: 'by', cc_by_nc: 'by-nc' };

export function element(rang: number, autre: Partial<ElementVu> = {}): ElementVu {
	const rayon = autre.rayon ?? 'musique';
	const [licence, ...alertes] = RISQUES[rang % RISQUES.length]!;
	return {
		id: `m${rang}`, rayon, titre: rang < TITRES.length ? TITRES[rang] : `${TITRES[rang % TITRES.length]} ${rang}`, auteur: AUTEURS[rang % AUTEURS.length],
		etiquettes: rang % 3 === 0 ? ['calme', 'piano'] : rang % 3 === 1 ? ['rythmé'] : [], licence,
		mesures: rayon === 'image' ? null : { duree_s: 12 + ((rang * 37) % 220), largeur: null, hauteur: null, images_par_s: null, codec_video: null, codec_son: 'aac' },
		adresse: rayon === 'image' ? 'm/affiche.jpg' : `m/son.webm?${rang}`, vignette: rayon === 'image' ? `affiche-${rang % 6}` : null,
		alertes, videos: rang % 4 === 0 ? 0 : rang % 4, cree_le: new Date(Date.UTC(2026, 11, 20) - rang * 86_400_000).toISOString(),
		...autre,
	};
}

export const rayonDe = (rayon: Rayon, nombre: number): ElementVu[] => Array.from({ length: nombre }, (_, rang) => element(rang, { rayon, id: `${rayon[0]}${rang}` }));

const CC_BY: LicenceNotee = { licence: 'cc_by', version_cc: '4.0', precision: '', fin: null };

/** La fiche complète d'un élément de la liste. */
export function fiche(vu: ElementVu, autre: Partial<Element> = {}, suite: Partial<Omit<ElementDetail, 'vu' | 'element'>> = {}): ElementDetail {
	const dite = <T extends Alerte['type']>(type: T) => vu.alertes.find((alerte): alerte is Extract<Alerte, { type: T }> => alerte.type === type);
	const lien = autre.lien ?? (dite('credit_incomplet') ? '' : 'https://www.exemple.fr/morceaux/12');
	const code = vu.licence === null ? undefined : CODES[vu.licence];
	return {
		vu,
		element: {
			version: 1, id: vu.id, revision: 1, rayon: vu.rayon, titre: vu.titre, auteur: vu.auteur, lien, fichier: `${vu.id}.m4a`, empreinte: 'e', octets: 3_200_000, mesures: vu.mesures,
			licence: vu.licence === null ? null : { ...CC_BY, licence: vu.licence, fin: dite('expire_bientot')?.le ?? dite('expiree')?.le ?? null }, credit: '', etiquettes: vu.etiquettes, content_id: dite('content_id') ? 'oui' : 'inconnu', preuves: [], reclamations: dite('reclamation_ouverte') ? [{ id: 'r0', texte: 'Le son est contesté.', video: null, reseau: null, reglee: false, cree_le: vu.cree_le }] : [], cree_le: vu.cree_le, modifie_le: vu.cree_le, ...autre,
		},
		credit: code === undefined || vu.auteur === '' || lien === '' ? null : credit(vu.titre, vu.auteur, lien, { code, modifie: false }),
		videos: Array.from({ length: vu.videos }, (_, rang) => ({ id: `v${rang + 1}`, titre: ['Le pain sans pétrir', 'Trois nœuds à connaître', 'Une balade au lac'][rang] })),
		preuves_abimees: [],
		...suite,
	};
}

/** Un élément où tout ce qui peut être à voir l'est : une preuve abîmée, une réclamation ouverte, une licence qui finit. */
export function chargee(): ElementDetail {
	const vu = element(0, { videos: 2, licence: 'abonnement', alertes: [{ type: 'expire_bientot', le: '2027-01-06', jours: 12 }, { type: 'content_id' }, { type: 'reclamation_ouverte' }] });
	return fiche(vu, {
		licence: { licence: 'abonnement', version_cc: '4.0', precision: 'Abonnement Claire Fontaine', fin: '2027-01-06' },
		preuves: [
			{ id: 'p1', nom: 'facture de décembre.pdf', fichier: 'p1.pdf', empreinte: 'e', octets: 42_000, ajoutee_le: '2026-12-13T09:00:00Z' },
			{ id: 'p2', nom: 'page de la licence.png', fichier: 'p2.png', empreinte: 'e', octets: 420_000, ajoutee_le: '2026-12-14T09:00:00Z' },
		],
		reclamations: [
			{ id: 'r1', texte: 'La vidéo est coupée dans deux pays.', video: 'v1', reseau: 'youtube', reglee: false, cree_le: '2026-12-15T09:00:00Z' },
			{ id: 'r2', texte: 'Réclamation levée après envoi de la facture.', video: null, reseau: 'instagram', reglee: true, cree_le: '2026-12-10T09:00:00Z' },
		],
	}, { preuves_abimees: ['p2'] });
}

const GESTES = ['modifier_element', 'retirer_elements', 'ajouter_preuves', 'retirer_preuve', 'ajouter_reclamation', 'regler_reclamation', 'retirer_reclamation'] as const;

type Options = { rayon?: Rayon; elements?: ElementVu[]; fiches?: ElementDetail[]; reponses?: Parameters<typeof banc>[1]; refus?: { [T in Action['type']]?: Erreur }; adresse?: string };

/** L'écran d'un rayon, où chaque geste réussit. `fiches` remplace la fiche fabriquée d'un élément. */
export async function ouvrirRayon(page: Page, { rayon = 'musique', elements = rayonDe(rayon, 12), fiches = [], reponses = {}, refus = {}, adresse }: Options = {}): Promise<Banc> {
	const joue = await banc(page, {
		bibliotheque: elements,
		element: (action: Extract<Action, { type: 'element' }>) => fiches.find(({ vu }) => vu.id === action.element) ?? fiche(elements.find(({ id }) => id === action.element)!),
		...Object.fromEntries(GESTES.map((geste) => [geste, FAIT])),
		annuler: { quoi: 'Musique : titre changé' },
		...reponses,
	}, refus);
	await page.route('**/affiche-*', (route) => {
		const teinte = Number(route.request().url().split('-').at(-1)) * 57;
		return route.fulfill({ contentType: 'image/svg+xml', body: `<svg xmlns="http://www.w3.org/2000/svg" width="90" height="160"><rect width="90" height="160" fill="hsl(${teinte} 35% 38%)"/><circle cx="45" cy="62" r="24" fill="hsl(${teinte} 45% 62%)"/></svg>` });
	});
	await page.goto(`/#/${adresse ?? { musique: 'musiques', bruitage: 'bruitages', voix: 'voix', image: 'images' }[rayon]}`);
	return joue;
}

/** Les demandes d'un type, dans l'ordre. */
export const demandes = <T extends Action['type']>({ demandes }: Banc, type: T): Extract<Action, { type: T }>[] => demandes.filter((action): action is Extract<Action, { type: T }> => action.type === type);
export const demander = (page: Page, reponse: string[] | string | null) => page.route(typeof reponse === 'object' && reponse !== null ? '**/choisir-fichiers' : '**/choisir', (route) => route.fulfill({ json: reponse }));
