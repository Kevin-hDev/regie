// Les médias des essais : fabriqués avec FFmpeg au premier besoin, dans .cache/, jamais dans le dépôt.
import { execFileSync } from 'node:child_process';
import { existsSync, mkdirSync, renameSync } from 'node:fs';
import path from 'node:path';

export const DOSSIER = '.cache/essais/medias';
export const TAILLES = { vertical: '360x640', horizontal: '640x360', carre: '480x480' };

const SON = ['-f', 'lavfi', '-i', 'sine=f=440:beep_factor=4:d=12'];
const image = (taille: string, duree = 12) => ['-f', 'lavfi', '-i', `testsrc2=s=${taille}:r=30:d=${duree}`];
const VP9 = ['-c:v', 'libvpx-vp9', '-b:v', '300k', '-deadline', 'realtime', '-c:a', 'libopus', '-shortest'];
const RECETTES: Record<string, string[]> = {
	...Object.fromEntries(Object.entries(TAILLES).map(([nom, taille]) => [`${nom}.webm`, [...image(taille), ...SON, ...VP9]])),
	'son.webm': [...SON, '-c:a', 'libopus'],
	'h264.mp4': [...image('360x640', 3), '-f', 'lavfi', '-i', 'sine=d=3', '-c:v', 'libx264', '-preset', 'ultrafast', '-pix_fmt', 'yuv420p', '-c:a', 'aac', '-shortest'],
	'court.mp4': [...image('180x320', 1), '-c:v', 'libx264', '-preset', 'ultrafast', '-pix_fmt', 'yuv420p'],
	// Un export de montage que le navigateur refuse.
	'prores.mov': [...image('360x640', 2), '-f', 'lavfi', '-i', 'sine=d=2', '-c:v', 'prores_ks', '-profile:v', '0', '-c:a', 'pcm_s16le', '-shortest'],
	'affiche.jpg': ['-f', 'lavfi', '-i', 'testsrc2=s=360x640', '-frames:v', '1'],
};

function ffmpeg(sortie: string, args: string[]): void {
	try {
		execFileSync('ffmpeg', ['-v', 'error', '-nostdin', '-y', ...args, sortie]);
	} catch (cause) {
		throw new Error((cause as NodeJS.ErrnoException).code === 'ENOENT' ? 'FFmpeg est introuvable : ces essais fabriquent leurs médias avec lui.' : `FFmpeg n'a pas pu fabriquer ${path.basename(sortie)}`, { cause });
	}
}

/** Le lieu d'un média, fabriqué s'il manque : à côté d'abord, puis renommé, car plusieurs essais tournent à la fois. */
export function media(nom: string): string {
	const lieu = path.join(DOSSIER, nom);
	if (existsSync(lieu)) return lieu;
	mkdirSync(DOSSIER, { recursive: true });
	const brouillon = path.join(DOSSIER, `${process.pid}-${nom}`);
	ffmpeg(brouillon, RECETTES[nom]!);
	renameSync(brouillon, lieu);
	return lieu;
}

export const fabriquer = () => Object.keys(RECETTES).forEach(media);

/** Le même film, au contenu unique : Régie reconnaît un fichier déplacé à son contenu. */
export const copieMarquee = (nom: string, sortie: string, marque: string) => ffmpeg(sortie, ['-i', media(nom), '-c', 'copy', '-metadata', `comment=${marque}`]);
