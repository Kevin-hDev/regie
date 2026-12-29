import assert from 'node:assert/strict';
import { afterEach, test } from 'node:test';
import { ouvrirWav } from './wav.ts';

const jamais = new AbortController().signal;
const vraiFetch = globalThis.fetch;
afterEach(() => { globalThis.fetch = vraiFetch; });

/** Le son que le moteur écrit : la trame `n` vaut `n` à gauche et `-n` à droite. */
function son(trames: number, changer: (vue: DataView) => void = () => {}): Uint8Array<ArrayBuffer> {
	const octets = new Uint8Array(44 + trames * 4);
	const vue = new DataView(octets.buffer);
	for (const [place, texte] of [[0, 'RIFF'], [8, 'WAVEfmt '], [36, 'data']] as const) octets.set(new TextEncoder().encode(texte), place);
	for (const [place, valeur] of [[4, 36 + trames * 4], [16, 16], [24, 48_000], [28, 192_000], [40, trames * 4]] as const) vue.setUint32(place, valeur, true);
	for (const [place, valeur] of [[20, 1], [22, 2], [32, 4], [34, 16]] as const) vue.setUint16(place, valeur, true);
	for (let n = 0; n < trames; n++) { vue.setInt16(44 + n * 4, n, true); vue.setInt16(46 + n * 4, -n, true); }
	changer(vue);
	return octets;
}
type Reponse = { status?: number; place?: (de: number, a: number, total: number) => string; corps?: (octets: Uint8Array<ArrayBuffer>) => Uint8Array<ArrayBuffer> };
/** Répond comme le moteur, sauf ce que `autrement` change à partir de la deuxième demande. */
function servir(octets: Uint8Array<ArrayBuffer>, autrement: Reponse = {}, des = 1) {
	const [demandes, corps]: [string[], ReadableStream[]] = [[], []];
	globalThis.fetch = async (_, demande) => {
		demande?.signal?.throwIfAborted();
		const plage = new Headers(demande?.headers).get('Range')!;
		demandes.push(plage);
		const [de, a] = plage.slice(6).split('-').map(Number);
		const { status = 206, place = (d, f, total) => `bytes ${d}-${f}/${total}`, corps: couper = (lus) => lus }: Reponse = demandes.length > des ? autrement : {};
		const reponse = new Response(couper(octets.slice(de, a + 1)), { status, headers: { 'Content-Range': place(de, a, octets.length) } });
		corps.push(reponse.body!);
		return reponse;
	};
	return { demandes, corps };
}

test('une plage rend ses deux voies ; au bout du son, ce qu’il reste, puis rien', async () => {
	const { demandes } = servir(son(1000));
	const wav = await ouvrirWav('x', jamais);
	assert.equal(wav.trames, 1000);
	assert.deepEqual([...await wav.lire(10, 3, jamais)], [10, -10, 11, -11, 12, -12]);
	assert.deepEqual([...await wav.lire(998, 50, jamais)], [998, -998, 999, -999]);
	assert.deepEqual((await wav.lire(1000, 50, jamais)).length, 0);
	await assert.rejects(wav.lire(0, 10, AbortSignal.abort()), { name: 'AbortError' });
	assert.deepEqual(demandes, ['bytes=0-43', 'bytes=84-95', 'bytes=4036-4043']);
});

test('un son plus court que ce qu’il annonce se lit jusqu’où il va', async () => {
	servir(son(10, (vue) => vue.setUint32(40, 4_000_000_000, true)));
	assert.equal((await ouvrirWav('x', jamais)).trames, 10);
});

test('un autre format se refuse', async () => {
	const changements: ((vue: DataView) => void)[] = [
		(vue) => vue.setUint8(0, 0), (vue) => vue.setUint8(8, 0), (vue) => vue.setUint8(36, 0),
		(vue) => vue.setUint16(20, 3, true), (vue) => vue.setUint16(22, 1, true), (vue) => vue.setUint32(24, 44_100, true), (vue) => vue.setUint16(34, 24, true),
	];
	for (const changer of changements) {
		servir(son(10, changer));
		await assert.rejects(ouvrirWav('x', jamais), /Son illisible \(format\)/);
	}
});

test('une réponse entière, d’une autre taille ou d’un autre endroit se refuse sans être lue', async () => {
	const fausses: Reponse[] = [{ status: 200 }, { status: 404 }, { place: () => '' }, { place: (de, a) => `bytes ${de}-${a + 4}/99999` }, { place: (de, a) => `bytes ${de - 4}-${a - 4}/99999` }, { place: (de, a) => `bytes ${de}-${a}/*` }];
	for (const autrement of fausses) {
		const { corps } = servir(son(100), autrement);
		const wav = await ouvrirWav('x', jamais);
		await assert.rejects(wav.lire(0, 10, jamais), /illisible/);
		assert.equal((await corps[1].getReader().read()).done, true, 'le reste ne se télécharge pas');
	}
	servir(son(100), { corps: (octets) => octets.slice(4) });
	await assert.rejects((await ouvrirWav('x', jamais)).lire(0, 10, jamais), /coupé en route/);
	servir(son(100), { status: 416 }, 0);
	await assert.rejects(ouvrirWav('x', jamais), /416/);
});
