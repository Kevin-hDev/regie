// Refuse un commit qui contient quelque chose de privé.
// Les mots à refuser ne sont pas ici, ils seraient alors publics : ils vivent dans .git/info/mots-prives.txt, un par ligne.
import { execFileSync } from 'node:child_process';
import { existsSync, readFileSync } from 'node:fs';
import { pathToFileURL } from 'node:url';
import { brotliDecompressSync } from 'node:zlib';

const PUBLIC = /kevin-hdev/gi;
const REGLES = [
	['chemin personnel', /(?:\/Users\/|\/home\/|[A-Za-z]:\\{1,2}[Uu]sers\\{1,2})(?!<|\$|exemple\b|runner\b)[\w.-]+/],
	['adresse e-mail', /[\w.+-]+@(?!users\.noreply\.github\.com|exemple\.|example\.)[\w-]+\.[a-z]{2,}/i],
	['lien de conversation', /claude\.ai\/(?:chat|code|artifact)/i],
];
const MEDIA = /\.(?:mp4|mov|m4v|webm|mkv|avi|wmv|flv|mxf|3gp|mpe?g|m2?ts|wav|mp3|m4a|aac|flac|ogg|opus|wma|aiff?|png|jpe?g|webp|gif|hei[cf]|avif|tiff?|bmp|psd|pdf|zip|7z|tar|t?gz|dmg|exe)$/i;
const MEDIAS_PERMIS = [/^exemple\//, /^docs\/images\//, /^crates\/appli\/icons\//, /^crates\/commandes\/bruitages\//, /^essais\/.*-snapshots\//];

/** @returns {string[]} ce qui est privé dans ce fichier */
export function chercher(nom, contenu, mots) {
	const trouves = [];
	if (MEDIA.test(nom) && !MEDIAS_PERMIS.some((permis) => permis.test(nom))) trouves.push(`${nom} : média hors de l'exemple`);
	// Écrit sur deux octets par lettre (UTF-16), un texte a un zéro après chacune.
	const texte = `${nom}\n${contenu}`.replaceAll('\0', '').replace(PUBLIC, '');
	for (const [quoi, regle] of REGLES) if (regle.test(texte)) trouves.push(`${nom} : ${quoi}`);
	const bas = texte.toLowerCase();
	for (const mot of mots) if (bas.includes(mot.toLowerCase())) trouves.push(`${nom} : mot privé`);
	return trouves;
}

/** Les textes cachés dans un média (titre, auteur, fichier de départ). Moins de huit lettres de suite, ce sont des octets au hasard. */
const dedans = (octets) => (octets.toString('latin1').match(/[\x20-\x7e\xa0-\xff]{8,}|(?:[\x20-\x7e]\0){8,}/g) ?? []).join('\n');

/**
 * Ce qu'une police woff2 dit d'elle (sa table « name ») et ce qui suit ses tables.
 * Lus bruts, ses tracés compressés imitent une adresse au hasard, et ses textes restent cachés.
 */
export function police(octets) {
	const { table, suite } = tableWoff2(octets, 5);
	return Buffer.concat([table, octets.subarray(suite)]);
}

/** Une table d'une woff2, par son rang dans la liste des tables connues (0 : « cmap », 5 : « name »), et où finissent les tables. */
export function tableWoff2(octets, voulue) {
	let place = 48;
	const entier = () => {
		let valeur = 0;
		for (;;) {
			const octet = octets[place++];
			valeur = valeur * 128 + (octet & 0x7f);
			if (octet < 0x80) return valeur;
		}
	};
	let [depart, debut, fin] = [0, 0, 0];
	for (let reste = octets.readUInt16BE(12); reste > 0; reste--) {
		const drapeau = octets[place++];
		const [table, sorte] = [drapeau & 0x3f, drapeau >> 6];
		if (table === 0x3f) place += 4;
		let longueur = entier();
		// glyf (10) et loca (11) sont transformées quand leur sorte est 0, les autres quand elle ne l'est pas.
		if (table === 10 || table === 11 ? sorte === 0 : sorte !== 0) longueur = entier();
		if (table === voulue) [debut, fin] = [depart, depart + longueur];
		depart += longueur;
	}
	const suite = place + octets.readUInt32BE(20);
	return { table: brotliDecompressSync(octets.subarray(place, suite)).subarray(debut, fin), suite };
}

const lire = (nom, octets) => {
	if (/\.woff2$/i.test(nom)) return dedans(police(octets));
	return MEDIA.test(nom) || /\.(?:icns|ico)$/.test(nom) ? dedans(octets) : octets.toString('utf8');
};

if (import.meta.url === pathToFileURL(process.argv[1] ?? '').href) {
	const octets = (...suite) => execFileSync('git', suite, { maxBuffer: 256 * 1024 * 1024 });
	const git = (...suite) => octets(...suite).toString('utf8');
	const liste = git('rev-parse', '--git-path', 'info/mots-prives.txt').trim();
	const mots = existsSync(liste) ? readFileSync(liste, 'utf8').split('\n').map((mot) => mot.trim()).filter(Boolean) : [];
	if (mots.length === 0) {
		console.error(`Rien de privé : pas de mots à refuser. Écris-les dans ${liste}, un par ligne ; sans eux, ce contrôle laisserait tout passer.`);
		process.exit(1);
	}
	const noms = (...suite) => git(...suite, '-z').split('\0').filter(Boolean);
	const fichiers = noms('ls-files', '--cached', '--others', '--exclude-standard').filter((nom) => existsSync(nom));
	const trouves = fichiers.flatMap((nom) => chercher(nom, lire(nom, readFileSync(nom)), mots));
	// Ce que Git va enregistrer n'est plus ce qui est sur le disque : corrigé après coup sans le redonner à Git, ou supprimé.
	const enAttente = noms('diff', '--name-only', '--no-renames');
	trouves.push(...enAttente.flatMap((nom) => chercher(nom, lire(nom, octets('show', `:${nom}`)), mots)).map((quoi) => `${quoi}, dans la version donnée à Git (git add)`));
	if (trouves.length > 0) {
		console.error(`Rien de privé : ${trouves.length} problème(s)\n${trouves.join('\n')}`);
		process.exit(1);
	}
	console.log(`Rien de privé : ${fichiers.length} fichiers vus, ${mots.length} mots refusés.`);
}
