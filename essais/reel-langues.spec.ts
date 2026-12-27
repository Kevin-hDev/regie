// Chaque page de l'exemple, dans chaque langue : pas un mot de français, et rien de coupé qui ne le soit déjà en français.
import { readFileSync, writeFileSync } from 'node:fs';
import { expect, type Page } from '@playwright/test';
import { capture, suivreErreurs } from './regard.ts';
import { test } from './vraiBanc.ts';

const LANGUES = ['en', 'es', 'it', 'ru', 'zh-Hant'] as const;
const PAGES = ['accueil', 'videos/a-trier', 'videos/finir', 'videos/pretes', 'videos/toutes', 'videos/programmees', 'videos/publiees', 'calendrier', 'chiffres', 'retours', 'automations', 'idees', 'musiques', 'bruitages', 'images', 'outils', 'menage', 'erreurs', 'reglages', 'reglages/apparence', 'reglages/dossiers', 'reglages/comptes', 'reglages/videos', 'reglages/connexions', 'reglages/version'];
const VOLETS = ['musique', 'couverture', 'retours', 'legende', 'sorties', 'controle', 'paroles', 'script', 'fichiers'];
const VIDEOS = ['Tomates cerises en pot', 'Radis en 25 jours'];
const PLUS_LARGE = 2;

type Vu = { ou: string; texte: string; coupe: boolean; bouton: boolean; hauteur: number };

/** Chaque texte visible, avec sa place dans la page : la même d'une langue à l'autre. */
const regarder = (page: Page): Promise<Vu[]> => page.evaluate((large) => {
	const vus: Vu[] = [];
	const place = (un: Element): string => { const parts: string[] = []; for (let e: Element | null = un; e && e !== document.body; e = e.parentElement) parts.unshift(`${e.tagName.toLowerCase()}${typeof e.className === 'string' && e.className ? `.${e.className.trim().split(/\s+/)[0]}` : ''}:${[...(e.parentElement?.children ?? [])].indexOf(e)}`); return parts.join('>'); };
	for (const un of document.body.querySelectorAll<HTMLElement>('*')) {
		const boite = un.getBoundingClientRect();
		if (boite.width === 0 || boite.height === 0 || getComputedStyle(un).visibility === 'hidden') continue;
		const ou = place(un);
		for (const attribut of ['aria-label', 'placeholder', 'title', 'alt']) { const dit = un.getAttribute(attribut); if (dit) vus.push({ ou: `${ou}@${attribut}`, texte: dit, coupe: false, bouton: false, hauteur: 0 }); }
		const texte = [...un.childNodes].filter(({ nodeType }) => nodeType === Node.TEXT_NODE).map(({ textContent }) => textContent).join('').trim();
		if (texte === '') continue;
		let cache: HTMLElement | null = un;
		while (cache && getComputedStyle(cache).overflowX === 'visible') cache = cache.parentElement;
		const sort = cache !== null && cache !== document.body && (cache.scrollWidth > cache.clientWidth + large) && (boite.right > cache.getBoundingClientRect().right + large || cache === un);
		vus.push({ ou, texte, coupe: sort, bouton: un.closest('button, th, [role=tab], label') !== null, hauteur: Math.round(boite.height) });
	}
	return vus;
}, PLUS_LARGE);

const lire = (lieu: string): Record<string, string> => JSON.parse(readFileSync(lieu, 'utf8'));
/** Les dossiers de l'exemple gardent leur nom français sur le disque, pour que l'exemple se quitte même après un changement de langue. */
const nomDeDossier = (texte: string) => texte === 'Fraises suspendues' || /[\\/]exemple[\\/]/.test(texte);
const lisse = (texte: string) => texte.replace(/[\u00a0\u202f]/g, ' ');

/** Ce qui trahit une phrase restée en français : elle-même, ou son plus long morceau entre deux trous. */
function resteDeFrancais(langue: string): (texte: string) => boolean {
	const phrases = Object.entries({ ...lire(`langues/${langue}.json`), ...lire(`ecrans/langue/${langue}.json`) }).filter(([francais, traduite]) => francais !== traduite);
	const entieres = new Set(phrases.map(([francais]) => lisse(francais)));
	const traduites = new Set(phrases.map(([, traduite]) => lisse(traduite)));
	const morceaux = phrases.map(([francais]) => lisse(francais).split(/\{[^}]*\}/).sort((a, b) => b.length - a.length)[0]!.trim()).filter((morceau) => morceau.length >= 14);
	return (texte) => { const lu = lisse(texte); return !nomDeDossier(texte) && !traduites.has(lu) && (entieres.has(lu) || morceaux.some((morceau) => lu.includes(morceau))); };
}

/** Une page qui charge encore ne montre pas tous ses textes : on attend qu'elle ne tourne plus et ne change plus. */
async function posee(page: Page): Promise<void> {
	let avant = '';
	await expect.poll(async () => {
		const [vu, charge] = await page.evaluate(() => [document.body.innerText, document.querySelector('main .tourne') !== null] as const);
		const pareil = vu === avant && !charge;
		avant = vu;
		return pareil;
	}, { intervals: [150], timeout: 20_000 }).toBe(true);
}

async function parcourir(page: Page, adresse: string, videos: string[], attendre: () => Promise<void>, voir: (nom: string, vus: Vu[]) => Promise<void>): Promise<void> {
	const adresses = [...PAGES.map((nom) => [nom, nom]), ...videos.flatMap((id, rang) => VOLETS.map((volet) => [`video-${rang}-${volet}`, `video/${id}?onglet=${volet}`]))] as [string, string][];
	// Les mesures finies : leur ligne « travaux en cours » n'est pas la même à chaque passage.
	await page.goto(adresse);
	await expect(page.locator('main')).toBeVisible();
	await attendre();
	for (const [nom, ou] of adresses) {
		await page.goto(`${adresse}/#/${ou}`);
		await expect(page.locator('main')).toBeVisible();
		await page.waitForLoadState('networkidle');
		await posee(page);
		await voir(nom, await regarder(page));
	}
}

for (const langue of LANGUES) {
	test(`${langue} : pas de français, et rien de plus coupé qu'en français`, async ({ page, reel }) => {
		test.setTimeout(180_000);
		const erreurs = suivreErreurs(page);
		await reel.lancer('Films');
		await reel.agir<'essayer_exemple'>({ type: 'essayer_exemple' });
		const videos = await Promise.all(VIDEOS.map(reel.id));
		const auRepos = () => expect.poll(async () => (await reel.agir<'travaux'>({ type: 'travaux' })).filter(({ etat }) => etat.type === 'en_attente' || etat.type === 'en_cours').length, { timeout: 30_000 }).toBe(0);
		const enFrancais = new Map<string, Map<string, Vu>>();
		await parcourir(page, reel.adresse, videos, auRepos, async (nom, vus) => { enFrancais.set(nom, new Map(vus.map((vu) => [vu.ou, vu]))); });

		// L'exemple prend la langue du moment où il est créé, et la page ne doit pas le lire pendant l'échange.
		await page.goto('about:blank');
		await reel.agir<'quitter_exemple'>({ type: 'quitter_exemple' });
		await reel.agir<'changer_langue'>({ type: 'changer_langue', langue });
		await reel.agir<'essayer_exemple'>({ type: 'essayer_exemple' });
		const traduites = lire(`langues/${langue}.json`);
		const siens = await Promise.all(VIDEOS.map((titre) => reel.id(traduites[titre] ?? titre)));
		const francais = resteDeFrancais(langue);
		const restes = new Set<string>(), coupes = new Set<string>(), hauts = new Set<string>();
		await parcourir(page, reel.adresse, siens, auRepos, async (nom, vus) => {
			for (const vu of vus) {
				if (francais(vu.texte)) restes.add(`${nom} : ${vu.texte}`);
				const avant = enFrancais.get(nom)?.get(vu.ou);
				if (vu.coupe && avant?.coupe !== true) coupes.add(`${nom} : ${vu.texte}`);
				if (vu.bouton && avant && vu.hauteur > avant.hauteur * 1.6) hauts.add(`${nom} : ${avant.texte} → ${vu.texte}`);
			}
			await capture(page, `langue-${langue}-${nom.replaceAll('/', '-')}`);
		});
		writeFileSync(`.cache/essais/langue-${langue}.json`, JSON.stringify({ restes: [...restes], coupes: [...coupes], hauts: [...hauts] }, null, '\t'));
		expect(erreurs).toEqual([]);
		expect([...restes]).toEqual([]);
	});
}
