// Des idées et des accroches fictives, et un banc joué qui les retient.
import type { Page } from '@playwright/test';
import type { Action } from '../ecrans/plateforme/contrat/Action.ts';
import type { GenreIdee } from '../ecrans/plateforme/contrat/GenreIdee.ts';
import type { Id } from '../ecrans/plateforme/contrat/Id.ts';
import type { IdeeVue } from '../ecrans/plateforme/contrat/IdeeVue.ts';
import type { Note } from '../ecrans/plateforme/contrat/Note.ts';
import type { Releve } from '../ecrans/plateforme/contrat/Releve.ts';
import { video } from './donneesEcrans.ts';
import { MOIS, banc as bancSorties, type Jeu } from './sortiesDonnees.ts';

export const releve = (id: string, le: string, vues: number | null, suite: Partial<Releve['chiffres']> = {}, par: Releve['par'] = 'utilisateur'): Releve => ({ id, le, par, chiffres: { vues, jaime: null, commentaires: null, partages: null, enregistrements: null, temps_moyen_s: null, partis_avant_3_s: null, ...suite } });

const idee = (id: string, genre: GenreIdee, phrase: string, rang: number, suite: Partial<Note> = {}, videos: Id[] = []): IdeeVue => ({
	videos,
	idee: { version: 1, id, revision: 1, note: { genre, phrase, notes: '', etiquettes: [], lien: '', ...suite }, creee_le: `2026-06-${String(rang).padStart(2, '0')}T08:00:00Z`, modifiee_le: '2026-06-16T08:00:00Z' },
});

/** La plus récente d'abord, comme le moteur les rend. */
export const IDEES: IdeeVue[] = [
	idee('i1', 'idee', 'Réparer une chaise en dix minutes', 14, { notes: 'Montrer la colle, les serre-joints, puis le résultat.', etiquettes: ['Atelier', 'Bois'], lien: 'https://exemple.test/chaise' }),
	idee('i2', 'idee', 'Le levain expliqué avec un bocal', 12, { etiquettes: ['Cuisine'] }, ['v3']),
	idee('i3', 'idee', 'Ranger un atelier minuscule', 10),
	idee('i4', 'idee', 'Trois erreurs avant de peindre un mur', 8, { etiquettes: ['Maison'] }),
	idee('a1', 'accroche', 'Tu jettes encore tes chaises cassées ?', 13, { etiquettes: ['Bois'] }, ['v3', 'v6']),
	idee('a2', 'accroche', 'Ce pain se fait tout seul pendant que tu dors, et tu vas te demander pourquoi tu as acheté du pain toutes ces années sans essayer une seule fois de le faire toi-même chez toi avec une cocotte en fonte.', 11),
	idee('a3', 'accroche', 'Personne ne regarde ce coin de ta cuisine', 9, { notes: 'Plan serré sur le dessous du meuble.' }),
];

export const RELEVES = {
	v3: {
		tiktok: [releve('r1', '2026-06-15T18:00:00Z', 800, { jaime: 20 }), releve('r2', '2026-06-16T10:00:00Z', 2000, { jaime: 61, partis_avant_3_s: 37.6 }), releve('r3', '2026-06-17T09:00:00Z', 12400, { jaime: 310, commentaires: 12, temps_moyen_s: 12.7, partis_avant_3_s: 35.5 }, 'ia')],
		instagram: [releve('r4', '2026-06-16T10:00:00Z', 950, { jaime: 40 })],
	},
	v6: { tiktok: [releve('r5', '2026-06-10T10:00:00Z', 4300, { jaime: 120 })] },
};

type Options = { idees?: IdeeVue[] } & Parameters<typeof bancSorties>[2];

export async function banc(page: Page, { idees = IDEES, adresse = 'idees', releves = RELEVES, ...reste }: Options = {}) {
	let notees = structuredClone(idees);
	let rang = 0;
	const autres = (jeu: Jeu) => {
		const change = () => { void jeu.annoncer({ type: 'idees' }); return { action: `i${(rang += 1)}` }; };
		jeu.origines.v3 = { idee: 'i2', accroche: 'a1' };
		jeu.origines.v6 = { idee: null, accroche: 'a1' };
		return {
			lire_texte: { contenu: 'Tu jettes encore tes chaises cassées ?', empreinte: 'e', modifiable: true, versions: [] },
			idees: () => notees,
			ecrire_idee: ({ idee: id, note }: Extract<Action, { type: 'ecrire_idee' }>) => {
				if (id === null) notees = [idee(`n${(rang += 1)}`, note.genre, note.phrase, 17, note), ...notees];
				else notees = notees.map((une) => (une.idee.id === id ? { ...une, idee: { ...une.idee, note } } : une));
				return change();
			},
			retirer_idees: ({ idees: ids }: Extract<Action, { type: 'retirer_idees' }>) => { notees = notees.filter((une) => !ids.includes(une.idee.id)); return change(); },
			rattacher: ({ video: id, idee: deIdee, accroche }: Extract<Action, { type: 'rattacher' }>) => {
				jeu.origines[id] = { idee: deIdee, accroche };
				notees = notees.map((une) => ({ ...une, videos: [...une.videos.filter((un) => un !== id), ...(une.idee.id === deIdee || une.idee.id === accroche ? [id] : [])] }));
				return change();
			},
			creer_video: ({ titre, idee: deIdee, accroche }: Extract<Action, { type: 'creer_video' }>) => {
				jeu.ajouter({ ...video(30), id: 'neuve', titre });
				jeu.origines.neuve = { idee: deIdee, accroche };
				void jeu.annoncer({ type: 'videos', videos: ['neuve'] });
				return { video: 'neuve', action: 'c2' };
			},
		};
	};
	return bancSorties(page, MOIS, { adresse, releves, autres, ...reste });
}
