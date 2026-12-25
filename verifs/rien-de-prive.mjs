// Refuse un commit qui contient quelque chose de privé.
// Les mots à refuser ne sont pas ici, ils seraient alors publics : ils vivent dans .git/info/mots-prives.txt, un par ligne.
import { execFileSync } from 'node:child_process';
import { existsSync, readFileSync } from 'node:fs';
import { pathToFileURL } from 'node:url';

const PUBLIC = /kevin-hdev/gi;
const REGLES = [
	['chemin personnel', /(?:\/Users\/|\/home\/|[A-Z]:\\Users\\)(?!<|\$|exemple\b|runner\b)[\w.-]+/],
	['adresse e-mail', /[\w.+-]+@(?!users\.noreply\.github\.com|exemple\.|example\.)[\w-]+\.[a-z]{2,}/i],
	['lien de conversation', /claude\.ai\/(?:chat|code|artifact)/i],
];
const MEDIA = /\.(?:mp4|mov|m4v|webm|mkv|wav|mp3|m4a|aac|flac|ogg|png|jpe?g|webp|gif|heic|pdf)$/i;
const MEDIAS_PERMIS = [/^exemple\//, /^docs\/images\//, /^crates\/appli\/icons\//, /^essais\/.*-snapshots\//];

/** @returns {string[]} ce qui est privé dans ce fichier */
export function chercher(nom, contenu, mots) {
	const trouves = [];
	if (MEDIA.test(nom) && !MEDIAS_PERMIS.some((permis) => permis.test(nom))) trouves.push(`${nom} : média hors de l'exemple`);
	const texte = `${nom}\n${contenu}`.replace(PUBLIC, '');
	for (const [quoi, regle] of REGLES) if (regle.test(texte)) trouves.push(`${nom} : ${quoi}`);
	const bas = texte.toLowerCase();
	for (const mot of mots) if (bas.includes(mot.toLowerCase())) trouves.push(`${nom} : mot privé`);
	return trouves;
}

/** Les textes cachés dans un média (titre, auteur, fichier de départ). Moins de huit lettres de suite, ce sont des octets au hasard. */
const dedans = (nom) => (readFileSync(nom, 'latin1').match(/[\x20-\x7e\xa0-\xff]{8,}/g) ?? []).join('\n');

if (import.meta.url === pathToFileURL(process.argv[1] ?? '').href) {
	const git = (...suite) => execFileSync('git', suite, { encoding: 'utf8', maxBuffer: 64 * 1024 * 1024 });
	const liste = git('rev-parse', '--git-path', 'info/mots-prives.txt').trim();
	const mots = existsSync(liste) ? readFileSync(liste, 'utf8').split('\n').map((mot) => mot.trim()).filter(Boolean) : [];
	if (mots.length === 0) {
		console.error(`Rien de privé : pas de mots à refuser. Écris-les dans ${liste}, un par ligne ; sans eux, ce contrôle laisserait tout passer.`);
		process.exit(1);
	}
	const fichiers = git('ls-files', '-z', '--cached', '--others', '--exclude-standard').split('\0').filter((nom) => nom && existsSync(nom));
	const trouves = fichiers.flatMap((nom) => chercher(nom, MEDIA.test(nom) || /\.(?:woff2|icns|ico)$/.test(nom) ? dedans(nom) : readFileSync(nom, 'utf8'), mots));
	if (trouves.length > 0) {
		console.error(`Rien de privé : ${trouves.length} problème(s)\n${trouves.join('\n')}`);
		process.exit(1);
	}
	console.log(`Rien de privé : ${fichiers.length} fichiers vus, ${mots.length} mots refusés.`);
}
