// Une vidéo écoutée, fictive. Le moteur joué retient les corrections, le modèle et les travaux, et les annonce comme le vrai.
import { expect, type Page } from '@playwright/test';
import type { Action } from '../ecrans/plateforme/contrat/Action.ts';
import type { EcouteVue } from '../ecrans/plateforme/contrat/EcouteVue.ts';
import type { Erreur } from '../ecrans/plateforme/contrat/Erreur.ts';
import type { EtatModele } from '../ecrans/plateforme/contrat/EtatModele.ts';
import type { OutilEcoute } from '../ecrans/plateforme/contrat/OutilEcoute.ts';
import type { ParolesVues } from '../ecrans/plateforme/contrat/ParolesVues.ts';
import type { Phrase } from '../ecrans/plateforme/contrat/Phrase.ts';
import type { Travail } from '../ecrans/plateforme/contrat/Travail.ts';
import { OUTIL } from './bancJoue.ts';
import { banc, detail, type Banc, type Forme } from './videoDonnees.ts';

/** À passer dans `motsDuMoteur.ts` au raccord : le moteur d'ici ne dit pas encore ces phrases, et `npm test` les y cherche. */
export const REFUS_PAROLES = {
	sansProgramme: { code: 'programme_absent', message: 'Il manque whisper.cpp, le programme qui écoute les paroles. Installe-le, puis relance Régie.', reessayable: false },
	sansModele: { code: 'introuvable', message: 'Il manque le modèle qui écoute. Télécharge-le dans Réglages, puis recommence.', reessayable: false },
	phraseChangee: { code: 'change_ailleurs', message: 'Cette phrase a changé entre-temps. Relis-la, puis recommence.', reessayable: false },
	autreFichier: { code: 'fichier_illisible', message: "Ce fichier n'est pas le modèle attendu. Choisis ggml-large-v3-turbo.bin, ou télécharge-le.", reessayable: false },
	coupe: { code: 'interne', message: "Le téléchargement s'est arrêté. Vérifie ta connexion, puis reprends-le : ce qui est déjà là est gardé.", reessayable: false },
	pasLeBon: { code: 'interne', message: "Le fichier reçu n'est pas le bon, Régie l'a effacé. Relance le téléchargement.", reessayable: false },
	enTravail: { code: 'occupe', message: 'Une écoute ou un téléchargement est en cours. Arrête-le, puis efface le modèle.', reessayable: true },
	jamaisEcoutee: { code: 'introuvable', message: "Cette vidéo n'a pas encore de paroles. Écoute-la d'abord.", reessayable: false },
} satisfies Record<string, Erreur>;

/** Les mots se partagent le temps de leur phrase. */
export function phrase(id: string, debut_s: number, fin_s: number, texte: string, corrigee = false): Phrase {
	const mots = texte.split(' ');
	const pas = (fin_s - debut_s) / mots.length;
	return { id, debut_s, fin_s, corrigee, mots: mots.map((mot, rang) => ({ texte: mot, debut_s: debut_s + rang * pas, fin_s: debut_s + (rang + 1) * pas })) };
}
export const PHRASES = [
	phrase('p1', 0.5, 2.5, 'Ce pain, on ne le pétrit jamais.'),
	phrase('p2', 3, 5.5, 'On mélange la farine, le sel et la levure dans un grand saladier.'),
	phrase('p3', 6, 8, "Après, on verse l'eau tiède d'un coup.", true),
	phrase('p4', 8.5, 11.5, 'Et on laisse dormir la pâte toute la nuit, sous un torchon.'),
];
/** Une phrase toutes les `pas` secondes, de deux à vingt mots : des lignes de toutes les hauteurs. */
export const longues = (combien: number, pas: number): Phrase[] => Array.from({ length: combien }, (_, rang) => phrase(`l${rang}`, rang * pas, (rang + 1) * pas, `Phrase ${rang}${' et encore un mot'.repeat(rang % 5)}`));

export const ecoute = (phrases: Phrase[] = PHRASES, suite: Partial<EcouteVue> = {}): EcouteVue => ({ phrases, langue: 'fr', ecoutees_le: '2026-03-04T10:20:00Z', d_avant: false, ...suite });
export const outil = (etat: EtatModele, suite: Partial<OutilEcoute> = {}): OutilEcoute => ({ ...OUTIL, modele: { ...OUTIL.modele, etat }, ...suite });
export const travail = (genre: Travail['genre'], etat: Travail['etat'], video: string | null = genre === 'ecoute' ? 'v1' : null, id: string = genre): Travail => ({ id, genre, video, etat });

type Options = { paroles?: Partial<ParolesVues>; outil?: OutilEcoute; travaux?: Travail[]; forme?: Forme; adresse?: string; /** Le dossier, et les fichiers, que la personne choisit. */ dossier?: string | null; fichiers?: string[]; reponses?: Parameters<typeof banc>[1]; refus?: { [T in Action['type']]?: Erreur } };
export type Ecoutee = Banc & {
	/** Ce que la prochaine lecture rendra. */ tenu: { paroles: ParolesVues; outil: OutilEcoute; travaux: Travail[] };
	/** Fait avancer un travail, et l'annonce. */ avancer: (id: string, etat: Travail['etat']) => Promise<void>;
	envois: <T extends Action['type']>(type: T) => Extract<Action, { type: T }>[];
};

export async function ecoutee(page: Page, { paroles, outil: pose = OUTIL, travaux = [], forme = 'vertical', adresse = 'video/v1?onglet=paroles', dossier = '/Films/Sorties', fichiers = ['/Téléchargements/ggml-large-v3-turbo.bin'], reponses = {}, refus = {} }: Options = {}): Promise<Ecoutee> {
	const tenu: Ecoutee['tenu'] = { paroles: { empeche: null, ecoute: ecoute(), ...paroles }, outil: pose, travaux };
	let joue: Banc | null = null;
	const lancer = (genre: Travail['genre']) => () => {
		const neuf = travail(genre, { type: 'en_attente' }, undefined, String(tenu.travaux.length));
		tenu.travaux = [...tenu.travaux, neuf];
		void joue!.annoncer({ type: 'travail', travail: neuf });
		return neuf;
	};
	const avancer = async (id: string, etat: Travail['etat']) => {
		await expect.poll(() => tenu.travaux.some((un) => un.id === id), `le travail ${id} est parti`).toBe(true);
		tenu.travaux = tenu.travaux.map((un) => (un.id === id ? { ...un, etat } : un));
		await joue!.annoncer({ type: 'travail', travail: tenu.travaux.find((un) => un.id === id)! });
	};
	joue = await banc(page, {
		video: detail(forme), paroles: () => tenu.paroles, outil_ecoute: () => tenu.outil, travaux: () => tenu.travaux,
		ecouter: lancer('ecoute'), telecharger_modele: lancer('telechargement'), choisir_modele: lancer('copie'),
		arreter_travail: ({ travail: id }: Extract<Action, { type: 'arreter_travail' }>) => { void avancer(id, { type: 'arrete' }); return null; },
		effacer_modele: () => { tenu.outil = outil({ type: 'absent' }); void joue!.annoncer({ type: 'outil_ecoute' }); return { action: null }; },
		corriger_phrase: ({ phrase: id, texte }: Extract<Action, { type: 'corriger_phrase' }>) => {
			const lue = tenu.paroles.ecoute!;
			tenu.paroles = { ...tenu.paroles, ecoute: { ...lue, phrases: lue.phrases.flatMap((une) => (une.id !== id ? [une] : texte === '' ? [] : [phrase(id, une.debut_s, une.fin_s, texte, true)])) } };
			void joue!.annoncer({ type: 'videos', videos: ['v1'] });
			return { action: 'a1' };
		},
		exporter_sous_titres: ({ format }: Extract<Action, { type: 'exporter_sous_titres' }>) => ({ nom: `Recette du pain.${format}` }),
		...reponses,
	}, refus);
	await page.route('**/choisir', (route) => route.fulfill({ json: dossier }));
	await page.route('**/choisir-fichiers', (route) => route.fulfill({ json: fichiers }));
	await page.goto(`/#/${adresse}`);
	return { ...joue, tenu, avancer, envois: (type) => joue!.demandes.filter((une) => une.type === type) as never };
}

export const volet = (page: Page) => page.getByRole('tabpanel', { name: 'Paroles' });
export const lignes = (page: Page) => page.getByRole('list', { name: 'Ce qui est dit' }).getByRole('listitem');
export const mot = (page: Page, nom: string) => page.locator('.mot', { hasText: new RegExp(`^${nom.replace(/[.?]/g, '\\$&')}$`) });
