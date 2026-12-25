// Fabrique les vidéos, les couvertures et la bibliothèque de `exemple/` : `node verifs/fabriquer-exemple.mjs [nom de vidéo… | bibliotheque]`.
// Les textes, eux, s'écrivent à la main dans `exemple/`.
import { spawn } from 'node:child_process';
import { once } from 'node:events';
import { mkdirSync, readdirSync, renameSync, statSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { fabriquerBibliotheque } from './exemple/bibliotheque.mjs';
import { HAUTEUR, LARGEUR } from './exemple/dessins.mjs';
import { avecPhotographe, PAR_SECONDE } from './exemple/images.mjs';
import { arrosage } from './exemple/scenes/arrosage.mjs';
import { basilic } from './exemple/scenes/basilic.mjs';
import { fraises } from './exemple/scenes/fraises.mjs';
import { menthe } from './exemple/scenes/menthe.mjs';
import { radisEnPot } from './exemple/scenes/radis.mjs';
import { tomates, tomatesV1, tomatesV2 } from './exemple/scenes/tomates.mjs';
import { vacances } from './exemple/scenes/vacances.mjs';
import { son } from './exemple/son.mjs';

const EXEMPLE = fileURLToPath(new URL('../exemple/', import.meta.url));
const POIDS_MAX = 6 * 1024 * 1024;
const BIBLIOTHEQUE = 'bibliotheque';

// `couverture` : la seconde photographiée. `tonique` : la note de départ du son, en hertz. Celle des radis est « Matin au balcon », au niveau que demandent les réseaux : c'est la vidéo prête à publier.
const VIDEOS = [
	{ sortie: 'tomates/tomates-v1.mp4', scene: tomatesV1, tonique: 220 },
	{ sortie: 'tomates/tomates-v2.mp4', scene: tomatesV2, tonique: 220 },
	{ sortie: 'tomates/tomates-final.mp4', scene: tomates, tonique: 220, couverture: 9 },
	{ sortie: 'basilic/basilic.mp4', scene: basilic, tonique: 247, couverture: 6 },
	{ sortie: 'radis/radis.mp4', scene: radisEnPot, tonique: 294, plus: 20.5, couverture: 7 },
	{ sortie: 'arrosage/arrosage.mp4', scene: arrosage, tonique: 196 },
	{ sortie: 'menthe/menthe.mp4', scene: menthe, tonique: 233, couverture: 6.5 },
	{ sortie: 'fraises/fraises.mp4', scene: fraises, tonique: 277 },
	{ sortie: 'vacances/ficelle.mp4', scene: vacances, tonique: 208 },
];

async function filmer({ sortie, scene, tonique, plus }, prendre) {
	const fichier = path.join(EXEMPLE, sortie);
	const aCote = `${fichier}.en-cours.mp4`;
	const { entree, filtre } = son(tonique, scene.duree, plus);
	const ffmpeg = spawn('ffmpeg', [
		'-v', 'error', '-nostdin', '-y', '-f', 'image2pipe', '-framerate', String(PAR_SECONDE), '-c:v', 'png', '-i', 'pipe:0', ...entree,
		'-vf', `scale=${LARGEUR}:${HAUTEUR}:out_color_matrix=bt709:out_range=tv,format=yuv420p`, '-af', filtre,
		'-c:v', 'libx264', '-preset', 'veryslow', '-crf', '24', '-profile:v', 'high', '-colorspace', 'bt709', '-color_primaries', 'bt709', '-color_trc', 'bt709',
		'-c:a', 'aac', '-b:a', '64k', '-ac', '1', '-t', String(scene.duree), '-map_metadata', '-1', '-fflags', '+bitexact', '-flags:v', '+bitexact', '-flags:a', '+bitexact',
		'-movflags', '+faststart', aCote,
	], { stdio: ['pipe', 'inherit', 'inherit'] });
	const fin = once(ffmpeg, 'close');
	for (let i = 0; i < Math.round(scene.duree * PAR_SECONDE); i++) {
		if (!ffmpeg.stdin.write(await prendre(scene, i / PAR_SECONDE))) await Promise.race([once(ffmpeg.stdin, 'drain'), fin]);
		if (ffmpeg.exitCode !== null) break;
	}
	ffmpeg.stdin.end();
	const [code] = await fin;
	if (code !== 0) throw new Error(`${sortie} : FFmpeg s'est arrêté (${code}).`);
	renameSync(aCote, fichier);
}

const voulues = process.argv.slice(2);
const inconnues = voulues.filter((nom) => nom !== BIBLIOTHEQUE && !VIDEOS.some(({ sortie }) => path.basename(sortie, '.mp4') === nom));
if (inconnues.length > 0) throw new Error(`Aucune vidéo de ce nom : ${inconnues.join(', ')}.`);

await avecPhotographe(async (prendre) => {
	for (const video of VIDEOS.filter(({ sortie }) => voulues.length === 0 || voulues.includes(path.basename(sortie, '.mp4')))) {
		mkdirSync(path.join(EXEMPLE, path.dirname(video.sortie)), { recursive: true });
		await filmer(video, prendre);
		if (video.couverture) writeFileSync(path.join(EXEMPLE, path.dirname(video.sortie), 'couverture.jpg'), await prendre(video.scene, video.couverture, { type: 'jpeg', quality: 84 }));
		console.log(`${video.sortie} : ${Math.round(statSync(path.join(EXEMPLE, video.sortie)).size / 1024)} Ko`);
	}
	if (voulues.length === 0 || voulues.includes(BIBLIOTHEQUE)) await fabriquerBibliotheque(path.join(EXEMPLE, BIBLIOTHEQUE), prendre);
});

const poids = readdirSync(EXEMPLE, { recursive: true, withFileTypes: true }).filter((f) => f.isFile()).reduce((somme, f) => somme + statSync(path.join(f.parentPath, f.name)).size, 0);
console.log(`exemple/ : ${(poids / 1024 / 1024).toFixed(2)} Mo`);
if (poids > POIDS_MAX) throw new Error('Trop lourd : tout est embarqué dans le programme, 6 Mo au plus.');
