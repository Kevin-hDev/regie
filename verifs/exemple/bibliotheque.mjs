// Les deux sons et l'image de la bibliothèque de l'exemple. Aucun enregistrement, aucune photo : tout est calculé ou dessiné ici.
import { execFileSync } from 'node:child_process';
import { mkdirSync, renameSync, statSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { C, arrosoir, feuille, goutte, groupe, pot, rect, soleil } from './dessins.mjs';
import { son } from './son.mjs';

const POIDS_MAX = 300 * 1024;

/** Une goutte qui tombe dans l'eau : une note très courte, qui monte. */
const ploc = (debut, f, force) => {
	// Jamais négatif : l'exponentielle déborderait avant la goutte, et tout le son avec elle.
	const t = `max(t-${debut},0)`;
	return `${force}*lt(t,${debut + 0.5})*exp(-20*${t})*(1-exp(-500*${t}))*sin(2*PI*(${f}*${t}+1400*${t}*${t}))`;
};
const PLOCS = [[0.1, 620, 0.42], [0.62, 840, 0.3], [0.98, 560, 0.4], [1.55, 760, 0.34], [1.74, 980, 0.22], [2.3, 600, 0.42], [2.86, 880, 0.28]];

const gouttes = (duree) => ({
	entree: ['-f', 'lavfi', '-i', `aevalsrc=exprs='${PLOCS.map((p) => ploc(...p)).join('+')}':s=44100:d=${duree}`],
	filtre: 'aecho=0.8:0.7:55|120:0.25|0.12',
});

const SONS = [
	{ sortie: 'matin-au-balcon.m4a', duree: 9, ...son(294, 9) },
	{ sortie: 'goutte-apres-goutte.m4a', duree: 4, ...gouttes(4) },
];

const JAUNE = {
	fond: '#FBE3B4',
	dessiner: () => [
		rect(0, 700, 540, 260, '#E9C27E'),
		`<circle cx="270" cy="470" r="236" fill="#FFF3D6"/>`,
		soleil(432, 150, 54, 0),
		...[[-48, 104], [46, 110], [-16, 132], [18, 126]].map(([tour, l], i) => feuille(172, 604, tour, l, i % 2 ? C.jeune : C.feuille)),
		pot(172, 604, 190, 150),
		groupe(arrosoir(0, 0, -16).replaceAll(C.metal, '#F2B01E').replaceAll('#73888F', '#CF8C0A'), { x: 356, y: 400, taille: 1.12 }),
		...[[168, 470], [186, 512], [158, 548]].map(([x, y]) => goutte(x, y, 0.8)),
	].join(''),
};

function encoder(dossier, { sortie, duree, entree, filtre }) {
	const fichier = path.join(dossier, sortie);
	const aCote = `${fichier}.en-cours.m4a`;
	execFileSync('ffmpeg', [
		'-v', 'error', '-nostdin', '-y', ...entree, '-af', filtre, '-c:a', 'aac', '-b:a', '96k', '-ac', '1', '-t', String(duree),
		'-map_metadata', '-1', '-fflags', '+bitexact', '-flags:a', '+bitexact', '-movflags', '+faststart', aCote,
	]);
	renameSync(aCote, fichier);
}

/** `prendre` : celui de `avecPhotographe`. */
export async function fabriquerBibliotheque(dossier, prendre) {
	mkdirSync(dossier, { recursive: true });
	for (const morceau of SONS) encoder(dossier, morceau);
	writeFileSync(path.join(dossier, 'arrosoir-jaune.jpg'), await prendre(JAUNE, 0, { type: 'jpeg', quality: 86 }));
	const poids = [...SONS.map(({ sortie }) => sortie), 'arrosoir-jaune.jpg'].reduce((somme, nom) => somme + statSync(path.join(dossier, nom)).size, 0);
	console.log(`bibliotheque/ : ${Math.round(poids / 1024)} Ko`);
	if (poids > POIDS_MAX) throw new Error('La bibliothèque de l’exemple pèse plus de 300 Ko.');
}
