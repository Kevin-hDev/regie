// Les fichiers qu'un montage lit, fabriqués dans .cache/ au premier besoin, et servis comme le moteur les sert : par morceaux d'un mégaoctet.
import { execFileSync } from 'node:child_process';
import { existsSync, mkdirSync, readFileSync, renameSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import type { Page } from '@playwright/test';
import { HERTZ } from '../ecrans/son/contexte.ts';

const DOSSIER = '.cache/essais/montage';
const MORCEAU = 1024 * 1024;

/** Chaque image porte son rang en huit bandes, noires ou blanches, de la plus légère à la plus lourde : on le relit même après compression. */
const NUMEROTEE = (duree: number) => ['-f', 'lavfi', '-i', `nullsrc=s=16x16:r=30:d=${duree},format=gray,geq=lum='255*mod(floor(N/pow(2,floor(X/2))),2)',scale=360:640:flags=neighbor,setsar=1`];
const H264 = ['-c:v', 'libx264', '-preset', 'ultrafast', '-pix_fmt', 'yuv420p', '-g', '15'];
const QUATRE_COINS = ['-f', 'lavfi', '-i', 'color=red:s=320x180:r=30:d=0.5,drawbox=x=160:y=0:w=160:h=90:color=lime:t=fill,drawbox=x=0:y=90:w=160:h=90:color=blue:t=fill,drawbox=x=160:y=90:w=160:h=90:color=white:t=fill'];
const RECETTES: Record<string, string[]> = {
	// Du bruit, pour dépasser un mégaoctet : c'est là que le moteur coupe.
	'longue.mp4': [...NUMEROTEE(8), '-vf', 'noise=alls=20:allf=t', ...H264, '-b:v', '3M'],
	'autre.mp4': [...NUMEROTEE(3), ...H264],
	// Un couchant qui se déplace : de quoi reconnaître une image de film sur une capture.
	'jardin.mp4': ['-f', 'lavfi', '-i', 'gradients=s=360x640:r=30:d=21:c0=0x24402a:c1=0xd9a441:c2=0x7a9a4a:n=3:speed=0.02', ...H264],
	'droite.mp4': [...QUATRE_COINS, ...H264],
	'recolte.png': ['-f', 'lavfi', '-i', 'gradients=s=640x800:d=1:c0=0x6b8f3a:c1=0xd8572a:n=2', '-frames:v', '1'],
	'son-seul.mp4': ['-f', 'lavfi', '-i', 'sine=d=1', '-c:a', 'aac'],
	'photo.png': ['-f', 'lavfi', '-i', 'color=black@0:s=400x400,format=rgba,drawbox=x=0:y=0:w=200:h=400:color=red@1:t=fill:replace=1', '-frames:v', '1'],
};

function poser(nom: string, fabriquer: (sortie: string) => void): string {
	const lieu = path.join(DOSSIER, nom);
	if (existsSync(lieu)) return lieu;
	mkdirSync(DOSSIER, { recursive: true });
	const brouillon = path.join(DOSSIER, `${process.pid}-${nom}`);
	fabriquer(brouillon);
	renameSync(brouillon, lieu);
	return lieu;
}
const ffmpeg = (args: string[]) => (sortie: string) => { execFileSync('ffmpeg', ['-v', 'error', '-nostdin', '-y', ...args, sortie]); };

/** Le même WAV que le moteur : deux voies, 16 bits, 48 000 Hz, l'en-tête en 44 octets. `echantillon` rend une valeur de -1 à 1. */
const wav = (secondes: number, echantillon: (rang: number) => number) => (sortie: string) => {
	const trames = secondes * HERTZ;
	const octets = Buffer.alloc(44 + trames * 4);
	octets.write('RIFF', 0); octets.writeUInt32LE(36 + trames * 4, 4); octets.write('WAVEfmt ', 8); octets.writeUInt32LE(16, 16);
	octets.writeUInt16LE(1, 20); octets.writeUInt16LE(2, 22); octets.writeUInt32LE(HERTZ, 24); octets.writeUInt32LE(HERTZ * 4, 28);
	octets.writeUInt16LE(4, 32); octets.writeUInt16LE(16, 34); octets.write('data', 36); octets.writeUInt32LE(trames * 4, 40);
	for (let rang = 0; rang < trames; rang++) for (const voie of [0, 1]) octets.writeInt16LE(Math.round(echantillon(rang) * 32767), 44 + rang * 4 + voie * 2);
	writeFileSync(sortie, octets);
};
/** Une rampe lente, au lieu d'une note : deux échantillons voisins diffèrent, donc un décalage d'un seul se voit. Sa longueur ne tombe
 * jamais juste dans une seconde : un décalage de deux secondes se voit aussi. */
const RAMPE = 12_011;
const rampe = (creux: number, haut: number) => (rang: number) => creux + ((haut - creux) * (rang % RAMPE)) / RAMPE;

const SONS: Record<string, (sortie: string) => void> = {
	'longue.wav': wav(8, rampe(0.1, 0.3)), 'autre.wav': wav(3, rampe(0.05, 0.15)),
	'voix.wav': wav(6, rampe(-0.2, -0.05)), 'musique.wav': wav(20, rampe(0.02, 0.22)), 'jardin.wav': wav(42, rampe(0.02, 0.22)),
};

export function fichier(nom: string): string {
	if (nom === 'couchee.mp4') return poser(nom, ffmpeg(['-display_rotation:v:0', '90', '-i', fichier('droite.mp4'), '-c', 'copy']));
	// Sa première image n'arrive qu'à une demi-seconde.
	if (nom === 'tardive.mp4') return poser(nom, ffmpeg(['-itsoffset', '0.5', '-i', fichier('autre.mp4'), '-c', 'copy']));
	// Une liste de lecture déguisée en vidéo, qui enverrait la page chercher ailleurs.
	if (nom === 'piege.mp4') return poser(nom, (sortie) => writeFileSync(sortie, '#EXTM3U\n#EXT-X-TARGETDURATION:2\n#EXTINF:2,\n/essai/autre.mp4\n#EXT-X-ENDLIST\n'));
	return poser(nom, SONS[nom] ?? ffmpeg(RECETTES[nom]!));
}

/** Répond à `/essai/<nom>`. `sansPlace` : comme un moteur qui n'autorise pas la page à lire `Content-Range`. `retenir` : une réponse qui se fait attendre. */
export async function servir(page: Page, { sansPlace = false, retenir = async () => {} }: { sansPlace?: boolean; retenir?: (nom: string, de: number) => Promise<void> } = {}): Promise<{ demandes: string[] }> {
	const demandes: string[] = [];
	await page.route('**/essai/*', async (route) => {
		const nom = path.basename(new URL(route.request().url()).pathname);
		demandes.push(nom);
		if (nom.startsWith('absent')) return route.fulfill({ status: 404 });
		const octets = readFileSync(fichier(nom));
		const demande = /^bytes=(\d+)-(\d*)$/.exec((await route.request().headerValue('range')) ?? '');
		if (demande === null) return route.fulfill({ status: 200, body: octets });
		const de = Number(demande[1]);
		await retenir(nom, de);
		const a = Math.min(demande[2] ? Number(demande[2]) : Infinity, de + MORCEAU - 1, octets.length - 1);
		const place: Record<string, string> = sansPlace ? {} : { 'Content-Range': `bytes ${de}-${a}/${octets.length}` };
		return route.fulfill({ status: 206, headers: { 'Accept-Ranges': 'bytes', ...place }, body: octets.subarray(de, a + 1) });
	});
	return { demandes };
}

/** Compte, du dehors, les images, les décodeurs et les textures que personne n'a rendus. Se joue dans la page ou dans un fil. */
export const compter = () => {
	const [images, decodeurs, textures] = [new Set<VideoFrame>(), new Set<VideoDecoder>(), new Set<WebGLTexture | null>()];
	const { createTexture, deleteTexture } = WebGL2RenderingContext.prototype;
	WebGL2RenderingContext.prototype.createTexture = function () { const texture = createTexture.call(this); textures.add(texture); return texture; };
	WebGL2RenderingContext.prototype.deleteTexture = function (texture) { textures.delete(texture); deleteTexture.call(this, texture); };
	const suivre = (image: VideoFrame) => { images.add(image); return image; };
	const { clone, close } = VideoFrame.prototype;
	VideoFrame.prototype.clone = function () { return suivre(clone.call(this)); };
	VideoFrame.prototype.close = function () { images.delete(this); close.call(this); };
	globalThis.VideoFrame = new Proxy(VideoFrame, { construct: (sorte, args) => suivre(Reflect.construct(sorte, args) as VideoFrame) });
	globalThis.VideoDecoder = new Proxy(VideoDecoder, {
		construct: (sorte, [reglages]: [VideoDecoderInit]) => {
			const decodeur = new sorte({ ...reglages, output: (image) => reglages.output(suivre(image)) });
			decodeurs.add(decodeur);
			return decodeur;
		},
	});
	Object.assign(globalThis, { reste: () => ({ textures: textures.size, images: images.size, decodeurs: [...decodeurs].filter(({ state }) => state !== 'closed').length }) });
};
/** À poser avant la page. */
export const compterCeQuiReste = (page: Page) => page.addInitScript(compter);
export type Reste = { reste: () => { textures: number; images: number; decodeurs: number } };
