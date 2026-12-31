// Les parcours d'un débutant : on part d'un montage vide, et le moteur joué pose ce qu'on ajoute comme le vrai (`poser.rs`).
// Chaque étape dit ce qui doit bouger ; tout le reste se compare, dans le montage et à l'écran.
import type { Action } from '../ecrans/plateforme/contrat/Action.ts';
import type { ElementVu } from '../ecrans/plateforme/contrat/ElementVu.ts';
import type { MediaMontage } from '../ecrans/plateforme/contrat/MediaMontage.ts';
import type { Montage } from '../ecrans/plateforme/contrat/Montage.ts';
import type { Phrase } from '../ecrans/plateforme/contrat/Phrase.ts';
import { pisteLibre } from '../ecrans/ecrans/montage/pistes/ouPoser.ts';
import { appliquer } from '../ecrans/montage/appliquer.ts';
import { calee, coupeProche, departDuSon } from '../ecrans/montage/temps.ts';
import { element, media, mediaVu } from './editeurDonnees.ts';
import { montagePlein, ouvrirPlein, partie, plan } from './montagePlein.ts';
import { expect, type Page } from './page.ts';
import { bouton } from './videoDonnees.ts';

type Ajout = Extract<Action, { type: 'ajouter_au_montage' }>;
type RayonSon = 'voix' | 'musique' | 'bruitage';
const PHOTO_S = 3;
/** À l'écran, un pixel vaut parfois plus d'un dixième de seconde. */
const PRES_PX = 2;

const VIDEO = media('verger', 'verger.mp4', 12);
export const FLEURS = Array.from({ length: 10 }, (_, rang) => media(`fleur${rang}`, `fleur${rang}.jpg`, 0, 'image'));
const son = (id: string, titre: string, rayon: RayonSon, duree_s: number): { element: ElementVu; media: MediaMontage } => {
	const neuf = element(id, titre, rayon);
	return { element: { ...neuf, mesures: { ...neuf.mesures!, duree_s } }, media: { ...media(id, titre, duree_s, 'son'), origine: { type: 'bibliotheque' } } };
};
const SONS = [son('visite', 'Visite du jardin', 'voix', 60), son('matin', 'Matin au jardin', 'musique', 180), son('secateur', 'Coup de sécateur', 'bruitage', 1.2)];
/** Une phrase toutes les 1,2 s, d'un bout à l'autre de la voix. */
const PHRASES: Phrase[] = Array.from({ length: 50 }, (_, rang) => {
	const [debut_s, fin_s] = [rang * 1.2, rang * 1.2 + 1];
	return { id: `s${rang}`, debut_s, fin_s, corrigee: false, mots: [{ texte: `semis ${rang + 1}`, debut_s, fin_s }] };
});

/** Les images d'abord, à la coupe la plus proche ; puis les sons, sur la première piste libre de leur sorte. */
function composer(avant: Montage, { ajouts, a_s }: Ajout, neuf: () => string): Montage {
	const trouves = ajouts.map((ajout) => {
		const de = ajout.type === 'element' ? SONS.map((un) => un.media) : [VIDEO, ...FLEURS];
		return de.find((un) => (ajout.type === 'element' ? un.id === ajout.element : ajout.type === 'lieu' ? ajout.lieu.endsWith(`/${un.nom}`) : ajout.type === 'fichier' && ajout.chemin.endsWith(`/${un.nom}`)))!;
	});
	let apres: Montage = { ...avant, medias: [...avant.medias, ...trouves.filter(({ id }) => !avant.medias.some((un) => un.id === id))] };
	if (a_s === null) return apres;
	const fait = (changements: Parameters<typeof appliquer>[2]) => {
		const suite = appliquer(apres, true, changements);
		if (typeof suite === 'string') throw new Error(`Le moteur joué refuse : ${suite}`);
		apres = suite;
	};
	const { rang } = coupeProche(avant, a_s);
	trouves.filter(({ genre }) => genre !== 'son').forEach((un, k) => fait([{ quoi: 'poser_plan', plan: plan(neuf(), un.id, calee(un.genre === 'image' ? PHOTO_S : un.mesures.duree_s, avant.format.images_par_s)), rang: rang + k }]));
	for (const { id, mesures: { duree_s } } of trouves.filter(({ genre }) => genre === 'son')) {
		const sorte = SONS.find((un) => un.media.id === id)!.element.rayon;
		const debut = departDuSon(apres, sorte, a_s);
		const piste = pisteLibre(apres, sorte, debut, debut + duree_s);
		const ici = piste ?? neuf();
		fait([...(piste === null ? [{ quoi: 'poser_piste' as const, id: ici, sorte, coupee: false }] : []), { quoi: 'poser_son', piste: ici, son: partie(neuf(), id, debut, null, sorte === 'musique' ? { volume: -19, fondu_fin_s: 1.5 } : {}) }]);
	}
	return apres;
}

/** Un montage vide. `dansLeVolet` : les fichiers déjà apportés, posés nulle part. */
export async function partirDeRien(page: Page, dansLeVolet: MediaMontage[] = [VIDEO, ...FLEURS]) {
	let rang = 0;
	const modele = montagePlein({ plans: [], pistes: [] });
	const vu = {
		...modele, montage: { ...modele.montage, medias: dansLeVolet },
		medias: Object.fromEntries([VIDEO, ...FLEURS, ...SONS.map((un) => un.media)].map(({ id, genre }) => [id, mediaVu({ legere: genre === 'son' ? null : genre === 'image' ? 'essai/recolte.png' : 'essai/jardin.mp4' })])),
		sons: [VIDEO, ...SONS.map((un) => un.media)].map(({ id }) => ({ media: id, vitesse: 1, garder_hauteur: true, adresse: 'essai/jardin.wav', niveaux: `m/niveaux-${id}` })),
	};
	const fini = (genre: string) => { void vivant.relire(); return { id: `t${rang += 1}`, genre, video: 'v1', etat: { type: 'fini', adresse: null } }; };
	const vivant: Awaited<ReturnType<typeof ouvrirPlein>> = await ouvrirPlein(page, vu, {
		bibliotheque: SONS.map((un) => un.element),
		examiner_depot: ({ lieux }: { lieux: string[] }) => lieux.map((lieu) => ({ type: 'connu', nom: lieu.split('/').at(-1), video: null })),
		ajouter_au_montage: (ajout: Ajout) => { vivant.inscrire(composer(vivant.etat.vu.montage, ajout, () => `neuf${rang += 1}`)); return fini('ajouter_au_montage'); },
		ecrire_sous_titres: () => {
			const { montage } = vivant.etat.vu;
			vivant.inscrire({ ...montage, sous_titres: { ...montage.sous_titres, medias: [{ media: 'visite', phrases: PHRASES }] } });
			return fini('ecrire_sous_titres');
		},
	} as never);
	await expect(page.locator('.pistes-vides')).toBeVisible();
	const montage = () => vivant.etat.vu.montage;
	return {
		montage, /** Celui d'avant chaque étape, pour tout annuler. */ passes: [] as Montage[], /** Les plans, dans l'ordre : « fleur0 3 ». */ plans: () => montage().plans.map((un) => `${un.media} ${Math.round(un.duree_s * 100) / 100}`),
		planDe: (media: string) => montage().plans.find((un) => un.media === media)!.id,
		sonDe: (media: string) => montage().pistes.flatMap(({ parties }) => parties).find((un) => un.morceau === media)!.id,
	};
}
export type Parcours = Awaited<ReturnType<typeof partirDeRien>>;

/** Où commence la règle, et ce que vaut une seconde, d'après ce qui y est écrit. */
async function echelle(page: Page): Promise<{ x: number; y: number; pxParS: number }> {
	return page.locator('.pistes-montage .graduations').evaluate((regle) => {
		const { x, y, height } = regle.getBoundingClientRect();
		const ecrits = [...regle.querySelectorAll('span')].flatMap((un) => { const lu = /^(\d+):(\d\d)$/.exec(un.textContent); return lu ? [{ s: Number(lu[1]) * 60 + Number(lu[2]), a: Number.parseFloat(getComputedStyle(un).left) }] : []; });
		const [premier, dernier] = [ecrits[0], ecrits.at(-1)!];
		return { x, y: y + height / 2, pxParS: (dernier.a - premier.a) / (dernier.s - premier.s) };
	});
}

type Vu = { debut: number; longueur: number };
/** Tout ce qui est posé, tel qu'on le voit : son début et sa longueur, en secondes de la règle. */
async function vus(page: Page): Promise<{ pxParS: number; poses: Record<string, Vu> }> {
	if (await page.locator('.pistes-vides').count() > 0) return { pxParS: 1, poses: {} };
	const { x, pxParS } = await echelle(page);
	const lus = await page.locator('.morceau [data-partie]').evaluateAll((tous) => tous.map((un) => { const { left, width } = un.closest('.morceau')!.getBoundingClientRect(); return [(un as HTMLElement).dataset.partie!, left, width] as const; }));
	return { pxParS, poses: Object.fromEntries(lus.map(([id, gauche, large]) => [id, { debut: (gauche - x) / pxParS, longueur: large / pxParS }])) };
}

/** Le contenu de chaque élément posé, sans sa place : ce qu'un geste sur un autre ne change jamais. */
const contenus = ({ plans, pistes, dessus }: Montage): Map<string, string> => new Map([...plans, ...pistes.flatMap(({ parties }) => parties), ...dessus].map((un) => [un.id, JSON.stringify({ ...un, ...('morceau' in un || 'contenu' in un ? { debut_s: 0 } : { transition: null }) })]));

type Attendu = { /** Ce qu'écrit le lecteur : « 1:00 ». */ duree: string; /** De combien de secondes chacun se déplace. */ bougent?: Record<string, number>; /** Ceux qu'on a touchés ou retirés. */ touches?: string[] };
/** Fait un geste, puis compare : la durée, et tout ce qui n'était pas touché. La musique, elle, va toujours jusqu'à la fin. */
export async function etape(page: Page, { montage, passes }: Parcours, faire: () => Promise<unknown>, { duree, bougent = {}, touches = [] }: Attendu): Promise<void> {
	const [avant, revision, contenu] = [await vus(page), montage().revision, contenus(montage())];
	passes.push(montage());
	const musiques = new Set(montage().pistes.filter(({ sorte }) => sorte === 'musique').flatMap(({ parties }) => parties.map(({ id }) => id)));
	await faire();
	await expect.poll(() => montage().revision, 'le geste arrive au moteur').toBeGreaterThan(revision);
	await expect(page.locator('.instant + .discret')).toHaveText(`/ ${duree}`);
	const reste = Object.entries(avant.poses).filter(([id]) => !touches.includes(id));
	await expect(async () => {
		const apres = await vus(page);
		// L'écran relit le montage après un ajout : un geste fait avant serait refusé, et le dirait.
		expect(Object.keys(apres.poses), 'tout ce qui est posé se voit').toEqual(expect.arrayContaining([...contenus(montage()).keys()]));
		const pres = PRES_PX / Math.min(avant.pxParS, apres.pxParS);
		for (const [id, { debut, longueur }] of reste) {
			expect(apres.poses[id], `${id} est toujours là`).toBeDefined();
			expect(Math.abs(apres.poses[id].debut - debut - (bougent[id] ?? 0)), `${id} : ${debut} puis ${apres.poses[id].debut}`).toBeLessThan(pres);
			if (musiques.has(id)) {
				const [fin, dite] = [apres.poses[id].debut + apres.poses[id].longueur, Number(duree.split(':')[0]) * 60 + Number(duree.split(':')[1])];
				expect(fin, 'la musique va jusqu’à la fin').toBeGreaterThan(dite - pres);
				expect(fin, 'et pas plus loin').toBeLessThan(dite + 1 + pres);
			} else expect(Math.abs(apres.poses[id].longueur - longueur), `${id} dure ${longueur} puis ${apres.poses[id].longueur}`).toBeLessThan(pres);
		}
	}).toPass({ timeout: 4000 });
	const neufs = contenus(montage());
	for (const [id, un] of contenu) if (!touches.includes(id)) expect(neufs.get(id), `${id} garde son contenu`).toBe(un);
}

/** « Annuler », geste après geste, jusqu'au montage vide : chaque pas rend exactement celui d'avant. Un montage vide n'a plus de barre d'outils : il reste le clavier. */
export async function toutAnnuler(page: Page, { montage, passes }: Parcours): Promise<void> {
	const sansRevision = (un: Montage) => ({ ...un, revision: 0 });
	for (const attendu of passes.toReversed()) {
		if (contenus(montage()).size > 0) await outil(page, 'Annuler').click();
		else { await expect(page.locator('.pistes-vides')).toBeVisible(); await page.keyboard.press('Meta+z'); }
		await expect.poll(() => sansRevision(montage())).toEqual(sansRevision(attendu));
	}
}

export async function auTrait(page: Page, t: number): Promise<void> {
	const { x, y, pxParS } = await echelle(page);
	await page.mouse.click(x + (t + 1 / 60) * pxParS, y);
}
export async function ajouterSon(page: Page, rayon: 'Voix' | 'Musiques' | 'Bruitages', titre: string): Promise<void> {
	await bouton(page, 'Sons').click();
	await page.getByRole('radio', { name: rayon }).click();
	await page.getByRole('button', { name: `Ajouter « ${titre} » au montage` }).click();
}
export const vignette = (page: Page, nom: string) => page.getByRole('list', { name: 'Fichiers du montage' }).locator('.media', { hasText: nom });
/** Tire un fichier du volet jusqu'à `t` secondes sur la piste vidéo, ou sur la place vide des pistes. */
export async function amener(page: Page, nom: string, t: number): Promise<void> {
	await bouton(page, 'Médias').click();
	const depart = (await vignette(page, nom).boundingBox())!;
	const rien = page.locator('.pistes-vides');
	const vide = await rien.count() > 0;
	const but = (await (vide ? rien : page.locator('.piste.film .rail')).boundingBox())!;
	const x = vide ? but.x + but.width / 2 : (({ x: debut, pxParS }) => debut + t * pxParS)(await echelle(page));
	await page.mouse.move(depart.x + depart.width / 2, depart.y + depart.height / 2);
	await page.mouse.down();
	await page.mouse.move(x, but.y + but.height / 2, { steps: 8 });
	await page.mouse.up();
}
/** Des fichiers lâchés depuis le bureau, tous d'un coup. */
export const lacher = (page: Page, noms: string[]) => page.route('**/evenements', (route) => route.fulfill({ contentType: 'text/event-stream', body: `retry: 100\n\nevent: depot\ndata: ${JSON.stringify(noms.map((nom) => `/jardin/${nom}`))}\n\n` }), { times: 1 });
export const outil = (page: Page, nom: string) => page.getByRole('toolbar').getByRole('button', { name: nom, exact: true });
/** De combien de pixels tirer pour avancer d'autant de secondes. */
export const enPx = async (page: Page, s: number): Promise<number> => (await echelle(page)).pxParS * s;
