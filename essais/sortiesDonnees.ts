// Des sorties fictives autour du mercredi 17 juin 2026, midi à Paris, et un banc joué qui retient ce qu'on y change, et l'annonce.
import type { Page } from '@playwright/test';
import { noterEnLigne, prevoir } from '../ecrans/donnees/sorties.ts';
import type { Action } from '../ecrans/plateforme/contrat/Action.ts';
import type { Compte } from '../ecrans/plateforme/contrat/Compte.ts';
import type { Id } from '../ecrans/plateforme/contrat/Id.ts';
import type { Chiffres } from '../ecrans/plateforme/contrat/Chiffres.ts';
import type { LigneChiffres } from '../ecrans/plateforme/contrat/LigneChiffres.ts';
import type { Releve } from '../ecrans/plateforme/contrat/Releve.ts';
import type { Erreur } from '../ecrans/plateforme/contrat/Erreur.ts';
import type { Reseau } from '../ecrans/plateforme/contrat/Reseau.ts';
import type { SortieVue } from '../ecrans/plateforme/contrat/SortieVue.ts';
import type { VideoVue } from '../ecrans/plateforme/contrat/VideoVue.ts';
import { demarrage } from './bancJoue.ts';
import { affiches, atelier, video } from './donneesEcrans.ts';
import { banc as bancVideo, detail, type Banc } from './videoDonnees.ts';

export const MIDI = '2026-06-17T10:00:00Z';
export const prevue = (reseau: Reseau, le: string): SortieVue => ({ reseau, prevue_le: le, sortie_le: null, lien: '' });
export const enLigne = (reseau: Reseau, le: string, lien = ''): SortieVue => ({ reseau, prevue_le: le, sortie_le: le, lien });
export const SANS_CHIFFRE: Chiffres = { vues: null, jaime: null, commentaires: null, partages: null, enregistrements: null, temps_moyen_s: null, partis_avant_3_s: null };
const TROIS = ['tiktok', 'instagram', 'youtube'] as const;

const limites = { duree_max_s: null, legende_max: null, hashtags_max: null } as unknown as Compte['reseaux'][Reseau];
export const COMPTE = { id: 'c', nom: 'Le fournil', reseaux: { tiktok: limites, instagram: limites, youtube: limites }, autre: '', son: { lufs: -14, ecart: 1, crete: -1 }, fige_s: null } as unknown as Compte;

/** Un mois déjà bien rempli : des sorties faites, une heure passée sans réponse, des sorties à venir, une case trop pleine. */
export const MOIS: VideoVue[] = [
	video(1, { sorties: TROIS.map((reseau) => prevue(reseau, '2026-06-17T15:30:00Z')) }),
	video(2, { sorties: [prevue('tiktok', '2026-06-17T07:00:00Z')] }),
	video(3, { sorties: TROIS.map((reseau) => enLigne(reseau, '2026-06-15T16:00:00Z', 'https://exemple.test/v3')) }),
	video(4, { affiche: null, sorties: [prevue('instagram', '2026-06-19T16:00:00Z')] }),
	video(5, { titre: 'Réparer une lampe ancienne sans rien casser, avec les outils que tout le monde a déjà chez soi', sorties: [prevue('tiktok', '2026-06-22T22:00:00Z')] }),
	video(6, { etape: { type: 'publiee' }, sorties: [enLigne('tiktok', '2026-06-09T10:00:00Z')] }),
	...Array.from({ length: 7 }, (_, rang) => video(10 + rang, { sorties: [prevue('tiktok', `2026-06-25T${String(7 + rang).padStart(2, '0')}:00:00Z`)] })),
	video(20, { etape: { type: 'publiee' }, sorties: [enLigne('youtube', '2026-06-02T16:30:00Z')] }),
	video(21),
];

/** Ce qu'un essai ajoute au moteur joué : des vidéos neuves, et les origines gardées dans leur fiche. */
export type Jeu = { ajouter: (video: VideoVue) => void; origines: Record<Id, { idee: Id | null; accroche: Id | null }>; annoncer: Banc['annoncer'] };
type Options = { comptes?: Compte[]; maintenant?: string; adresse?: string; refus?: { [T in Action['type']]?: Erreur }; affichees?: boolean; releves?: Record<Id, Partial<Record<Reseau, Releve[]>>>; autres?: (jeu: Jeu) => Record<string, unknown> };

/** L'horloge s'arrête à `maintenant` ; les sorties changées le restent, comme dans le moteur. */
export async function banc(page: Page, videos: VideoVue[], { comptes = [COMPTE], maintenant = MIDI, adresse = 'calendrier', refus = {}, releves = {}, autres }: Options = {}): Promise<Banc> {
	await page.clock.setFixedTime(new Date(maintenant));
	await affiches(page);
	let vues = videos;
	const complet = atelier();
	let actions = 0;
	const changer = (id: string, suite: (vue: VideoVue) => Partial<VideoVue>) => {
		vues = vues.map((vue) => (vue.id === id ? { ...vue, ...suite(vue) } : vue));
		void joue.annoncer({ type: 'videos', videos: [id] });
		return { action: `a${(actions += 1)}` };
	};
	const gardes = structuredClone(releves);
	const relevesDe = (video: Id, reseau: Reseau) => gardes[video]?.[reseau] ?? [];
	const ecrireReleves = (video: Id, reseau: Reseau, suite: Releve[]) => changer(video, () => { gardes[video] = { ...gardes[video], [reseau]: suite }; return {}; });
	const jeu: Jeu = { ajouter: (neuve) => { vues = [...vues, neuve]; }, origines: {}, annoncer: (evenement) => joue.annoncer(evenement) };
	const joue: Banc = await bancVideo(page, {
		demarrage: demarrage({ ...complet, fiche: { ...complet.fiche, comptes } }),
		videos: () => vues,
		video: ({ video: id }: { video: string }) => {
			const vue = vues.find((une) => une.id === id)!;
			const base = detail('vertical', { id, titre: vue.titre });
			const sorties = Object.fromEntries(vue.sorties.map(({ reseau, ...reste }) => [reseau, { ...reste, releves: relevesDe(id, reseau) }]));
			return { ...base, vue, fiche: { ...base.fiche, etape: vue.etape, sorties, ...jeu.origines[id] } };
		},
		planifier: ({ video: id, reseaux, le }: Extract<Action, { type: 'planifier' }>) => changer(id, ({ sorties }) => ({ sorties: prevoir(sorties, reseaux, le) })),
		constater: ({ video: id, le, liens }: Extract<Action, { type: 'constater' }>) => changer(id, ({ sorties }) => ({ sorties: noterEnLigne(sorties, le, liens) })),
		classer: ({ videos: ids, etape }: Extract<Action, { type: 'classer' }>) => { for (const id of ids) changer(id, () => ({ etape })); return { action: 'c1' }; },
		annuler: { action: null },
		chiffres: (): LigneChiffres[] => vues.flatMap(({ id, sorties }) => sorties.flatMap(({ reseau, sortie_le }) => {
			if (sortie_le === null) return [];
			const tous = [...relevesDe(id, reseau)].sort((a, b) => Date.parse(a.le) - Date.parse(b.le));
			const chiffres = tous.reduce((anciens, { chiffres: lus }) => ({ ...anciens, ...Object.fromEntries(Object.entries(lus).filter(([, valeur]) => valeur !== null)) }), SANS_CHIFFRE);
			return [{ video: id, reseau, sortie_le, dernier: tous.at(-1) ?? null, chiffres, releves: tous.length }];
		})).sort((a, b) => Date.parse(b.sortie_le) - Date.parse(a.sortie_le)),
		noter_chiffres: ({ video: id, reseau, releve, le, chiffres }: Extract<Action, { type: 'noter_chiffres' }>) => {
			const autresReleves = relevesDe(id, reseau).filter((un) => un.id !== releve);
			return ecrireReleves(id, reseau, [...autresReleves, { id: releve ?? `r${(actions += 1)}`, le, chiffres, par: 'utilisateur' }]);
		},
		retirer_chiffres: ({ video: id, reseau, releve }: Extract<Action, { type: 'retirer_chiffres' }>) => ecrireReleves(id, reseau, relevesDe(id, reseau).filter((un) => un.id !== releve)),
		...autres?.(jeu),
	}, refus);
	await page.goto(`/#/${adresse}`);
	return joue;
}
