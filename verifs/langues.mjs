// Les phrases à traduire, tirées du code, et ce qui cloche dans chaque traduction. `node verifs/langues.mjs en` écrit celles qui manquent en anglais.
import { globSync, readFileSync } from 'node:fs';
import { parseSync } from 'vite';
import { LICENCES } from '../ecrans/plateforme/contrat/licences.ts';
import { RESEAUX } from '../ecrans/plateforme/contrat/reseaux.ts';

/** Combien de formes la langue accorde ; le choix de la forme est dans ecrans/langue/dire.ts et crates/langues/src/accord.rs. */
export const FORMES = { en: 2, es: 2, it: 2, ru: 3, 'zh-Hant': 1 };
export const CATALOGUES = { ecrans: 'ecrans/langue', moteur: 'langues' };
const lire = (fichier) => readFileSync(fichier, 'utf8');
export const catalogue = (cote, langue) => JSON.parse(lire(`${CATALOGUES[cote]}/${langue}.json`));

function visiter(noeud, voir) {
	if (Array.isArray(noeud)) return noeud.forEach((un) => visiter(un, voir));
	if (noeud === null || typeof noeud !== 'object') return;
	voir(noeud);
	Object.values(noeud).forEach((un) => visiter(un, voir));
}

/** Chaque endroit où la phrase sert ; un mot court ne se comprend qu'avec la ligne qui l'emploie. */
function ranger(phrases, phrase, ou, code) {
	const deja = phrases.get(phrase) ?? [];
	phrases.set(phrase, [...deja, phrase.length > 30 ? ou : `${ou} ${code.trim().slice(0, 160)}`]);
}

function desEcrans(moteur) {
	const phrases = new Map();
	// Ce que `ditDuMoteur` affiche, sans les noms propres, que le moteur ne donne pas à traduire.
	for (const texte of [...LICENCES.flatMap(({ nom, resume }) => [nom, resume]), ...RESEAUX.map(({ reserve }) => reserve)]) if (moteur.has(texte)) phrases.set(texte, moteur.get(texte));
	for (const fichier of globSync('ecrans/**/*.{ts,tsx}').filter((un) => !/\.test\.|contrat\/|langue\/dire\.ts/.test(un)).sort()) {
		const texte = lire(fichier);
		if (!texte.includes('langue/dire.ts')) continue;
		const lignes = texte.split('\n');
		const noter = (phrase, debut) => { const ligne = texte.slice(0, debut).split('\n').length; ranger(phrases, phrase, `${fichier}:${ligne}`, lignes[ligne - 1]); };
		visiter(parseSync(fichier, texte).program, ({ type, start, callee, tag, quasi, arguments: donnes }) => {
			if (type === 'TaggedTemplateExpression' && tag.name === 'dit') noter(quasi.quasis.map(({ value }, rang) => (rang === 0 ? '' : `{${rang - 1}}`) + value.cooked).join(''), start);
			if (type !== 'CallExpression' || callee.name !== 'dit') return;
			if (typeof donnes[0]?.value !== 'string') throw new Error(`${fichier} : dit(…) attend une phrase écrite sur place`);
			noter(donnes[0].value, start);
		});
	}
	return phrases;
}

/** Ce que Rust lit entre deux guillemets : ses échappements, et une barre en fin de ligne qui recolle la suivante. */
const deRust = (ecrit) => ecrit.replace(/\\\n\s*/g, '').replace(/\\u\{([0-9a-f]+)\}/gi, (_, code) => String.fromCodePoint(Number.parseInt(code, 16))).replace(/\\(.)/g, (_, signe) => ({ n: '\n', t: '\t' })[signe] ?? signe);

function duMoteur() {
	const phrases = new Map();
	for (const fichier of globSync('crates/*/src/**/*.rs').filter((un) => !/crates\/dit\/|\/essais/.test(un)).sort()) {
		const texte = lire(fichier).replace(/^\s*\/\/.*$/gm, '');
		const lignes = texte.split('\n');
		for (const { 1: ecrit, index } of texte.matchAll(/\bdit!\(\s*"((?:[^"\\]|\\[^])*)"/g)) { const ligne = texte.slice(0, index).split('\n').length; ranger(phrases, deRust(ecrit), `${fichier}:${ligne}`, lignes[ligne - 1]); }
	}
	return phrases;
}

export function aTraduire() {
	const moteur = duMoteur();
	return { ecrans: desEcrans(moteur), moteur };
}

const TROU = /\{([^{}#]*)(?:#([^{}]*))?\}/g;
/** « {} » compte : la phrase traduite peut nommer les siens « {1} … {0} » pour en changer l'ordre. */
const trous = (phrase) => { let rang = 0; return [...new Set([...phrase.matchAll(TROU)].filter(([, , formes]) => formes === undefined).map(([, dedans]) => { const [nom, forme] = dedans.split(':'); return `{${nom === '' ? rang++ : nom}${forme === undefined ? '' : `:${forme}`}}`; }))].sort(); };
const accords = (phrase) => [...phrase.matchAll(TROU)].filter(([, , formes]) => formes !== undefined);

/** Ce qui ferait une phrase fausse ou bancale à l'écran, en mots ; vide quand rien ne cloche. */
export function defauts(francais, traduite, langue) {
	const dits = [];
	if (typeof traduite !== 'string' || traduite.trim() === '') return ['vide'];
	const sontPareils = trous(francais).join() === trous(traduite).join();
	if (!sontPareils) dits.push(`trous ${trous(francais).join(' ') || 'aucun'} → ${trous(traduite).join(' ') || 'aucun'}`);
	const nombres = new Set([...accords(francais).map(([, nom]) => nom), ...trous(francais).map((trou) => trou.slice(1, -1).split(':')[0])]);
	for (const [tout, nom, formes] of accords(traduite)) {
		if (!nombres.has(nom)) dits.push(`${tout} : nombre inconnu`);
		if (formes.split('|').length !== FORMES[langue]) dits.push(`${tout} : ${FORMES[langue]} forme(s) attendue(s)`);
	}
	// La ponctuation chinoise porte déjà son blanc : « 、 » suffit là où le français écrit « , » et une espace.
	const fin = /\s$/.test(francais) && !(langue === 'zh-Hant' && /[、，。：；！？]$/u.test(traduite));
	if (/^\s/.test(francais) !== /^\s/.test(traduite) || fin !== /\s$/.test(traduite)) dits.push('espace au bord');
	if (/[«»]/.test(traduite) && !['es', 'it', 'ru'].includes(langue)) dits.push('guillemets français');
	// Après un mot seulement : une liste de signes interdits (« / \\ : * ») garde ses espaces.
	if (/[\p{L}\p{N}})”»」]\s[:;?!]/u.test(traduite)) dits.push('espace devant la ponctuation');
	return dits;
}

if (import.meta.main) {
	const langue = process.argv[2];
	if (!Object.hasOwn(FORMES, langue)) throw new Error(`Langue attendue : ${Object.keys(FORMES).join(', ')}`);
	const manquantes = Object.entries(aTraduire()).flatMap(([cote, phrases]) => { const faites = catalogue(cote, langue); return [...phrases].filter(([phrase]) => !Object.hasOwn(faites, phrase)).map(([phrase, ou]) => ({ cote, phrase, ou })); });
	console.log(JSON.stringify(manquantes, null, '\t'));
}
