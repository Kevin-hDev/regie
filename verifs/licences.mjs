// Écrit `ecrans/public/licences.txt` : la licence de chaque brique livrée avec Régie, relevée à la construction.
import { execFileSync } from 'node:child_process';
import { existsSync, readdirSync, readFileSync, writeFileSync } from 'node:fs';
import { basename, dirname, extname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { POLICES } from '../ecrans/montage/polices.ts';

const GROUPES = ['Régie', 'Programmes livrés', 'Polices', 'Bruitages', 'Logos', 'Transitions', 'Briques Rust', 'Briques JavaScript'];
const INTRO = 'Régie est faite avec les briques ci-dessous. Voici la liste, puis le texte de chaque licence.';
const FICHIER_DE_LICENCE = /^(license|licence|copying|notice|unlicense|copyright)/i;
const TRAIT = '-'.repeat(72);

/** Le texte type d'une brique livrée sans fichier. Parmi plusieurs choix : MIT, sinon Apache, sinon le premier connu. */
export function texteType(licence, types) {
	const choix = (licence ?? '').replace(/[()]/g, '').split(/\s+OR\s+|\//).map((c) => c.trim());
	const pris = ['MIT', 'Apache-2.0', ...choix].find((c) => choix.includes(c) && Object.hasOwn(types, c));
	return pris ? types[pris] : null;
}

/** `briques` : { groupe, nom, version?, licence?, auteurs, textes }. */
export function assembler(briques, types) {
	const rangees = [...briques].sort((a, b) => GROUPES.indexOf(a.groupe) - GROUPES.indexOf(b.groupe) || a.nom.localeCompare(b.nom, 'fr'));
	const titre = (b) => [b.nom, b.version].filter(Boolean).join(' ');
	const textes = new Map();
	for (const brique of rangees) {
		let siens = brique.textes;
		let signature = titre(brique);
		if (siens.length === 0) {
			const type = texteType(brique.licence, types);
			if (type === null) throw new Error(`Aucun texte de licence pour ${signature} (${brique.licence ?? 'licence non dite'}).`);
			siens = [type];
			if (brique.auteurs.length > 0) signature += ` (auteurs : ${brique.auteurs.join(', ')})`;
		}
		for (const texte of siens) {
			const propre = texte.replace(/\r\n?/g, '\n').trim();
			textes.set(propre, [...(textes.get(propre) ?? []), signature]);
		}
	}
	const liste = GROUPES.flatMap((groupe) => {
		const siennes = rangees.filter((b) => b.groupe === groupe);
		return siennes.length === 0 ? [] : [`${groupe}\n\n${siennes.map((b) => [titre(b), b.licence].filter(Boolean).join(' — ')).join('\n')}`];
	});
	const blocs = [...textes].map(([texte, noms]) => `${TRAIT}\n${[...new Set(noms)].join(', ')}\n\n${texte}`);
	return `${[INTRO, ...liste, ...blocs].join('\n\n')}\n`;
}

const lire = (chemin) => readFileSync(chemin, 'utf8');

function fichiersDeLicence(dossier) {
	return readdirSync(dossier, { withFileTypes: true })
		.filter((f) => f.isFile() && FICHIER_DE_LICENCE.test(f.name))
		.map((f) => f.name)
		.sort()
		.map((nom) => lire(join(dossier, nom)));
}

/** Les briques Rust liées dans l'appli pour cet ordinateur : ni celles des essais, ni celles de la construction. */
function briquesRust(racine) {
	const executer = (commande, args) => execFileSync(commande, args, { cwd: racine, encoding: 'utf8', maxBuffer: 64 * 1024 * 1024 });
	const hote = /^host: (.+)$/m.exec(executer('rustc', ['-vV']))?.[1];
	if (!hote) throw new Error('rustc ne dit pas pour quel ordinateur il construit.');
	const { packages, resolve } = JSON.parse(executer('cargo', ['metadata', '--offline', '--locked', '--format-version', '1', '--filter-platform', hote]));
	const noeuds = new Map(resolve.nodes.map((n) => [n.id, n]));
	const depart = packages.find((p) => p.name === 'regie-appli')?.id;
	const vus = new Set([depart]);
	for (const id of vus) {
		for (const lien of noeuds.get(id).deps) {
			if (lien.dep_kinds.some((k) => k.kind === null)) vus.add(lien.pkg);
		}
	}
	return packages
		.filter((p) => vus.has(p.id) && p.source !== null)
		.map((p) => ({ groupe: 'Briques Rust', nom: p.name, version: p.version, licence: p.license, auteurs: p.authors, textes: fichiersDeLicence(dirname(p.manifest_path)) }));
}

function briquesJavaScript(racine) {
	return Object.entries(JSON.parse(lire(join(racine, 'package-lock.json'))).packages)
		.filter(([chemin, p]) => chemin !== '' && !p.dev)
		.map(([chemin, p]) => ({ groupe: 'Briques JavaScript', nom: chemin.split('node_modules/').at(-1), version: p.version, licence: p.license, auteurs: [], textes: fichiersDeLicence(join(racine, chemin)) }));
}

function ecrire(racine) {
	const seul = (groupe, nom, licence, chemin) => ({ groupe, nom, licence, auteurs: [], textes: [lire(chemin)] });
	const livres = join(racine, 'outils/programmes/licences');
	const types = join(racine, 'verifs/licences-types');
	const briques = [
		seul('Régie', 'Régie', 'MIT', join(racine, 'LICENSE')),
		...POLICES.map(({ cle, nom, licence = 'OFL-1.1' }) => seul('Polices', nom, licence, join(racine, `ecrans/public/polices/${cle}.txt`))),
		{ groupe: 'Bruitages', nom: 'Bruitages livrés', licence: 'CC0-1.0', auteurs: [], textes: ['SOURCES.txt', 'CC0-1.0.txt'].map((f) => lire(join(racine, 'crates/commandes/bruitages', f))) },
		seul('Logos', 'Simple Icons', 'CC0-1.0', join(racine, 'ecrans/composants/LICENCE-logos.txt')),
		seul('Transitions', 'gl-transitions', 'MIT', join(racine, 'ecrans/montage/transitions/LICENSE')),
		// Le dossier arrive avec les programmes livrés.
		...(existsSync(livres) ? readdirSync(livres).map((f) => seul('Programmes livrés', basename(f, extname(f)), undefined, join(livres, f))) : []),
		...briquesRust(racine),
		...briquesJavaScript(racine),
	];
	const connus = Object.fromEntries(readdirSync(types).map((f) => [basename(f, '.txt'), lire(join(types, f))]));
	writeFileSync(join(racine, 'ecrans/public/licences.txt'), assembler(briques, connus));
}

if (process.argv[1] === fileURLToPath(import.meta.url)) ecrire(fileURLToPath(new URL('..', import.meta.url)));
