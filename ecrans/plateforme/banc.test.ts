import assert from 'node:assert/strict';
import { afterEach, test } from 'node:test';
import { creerBanc } from './banc.ts';

const vraiFetch = globalThis.fetch;
afterEach(() => { globalThis.fetch = vraiFetch; });

const repondre = (statut: number, corps: unknown, recu: [string, unknown][] = []) => {
	globalThis.fetch = (async (adresse: string, options?: RequestInit) => {
		recu.push([adresse, JSON.parse(String(options?.body ?? 'null'))]);
		return new Response(JSON.stringify(corps), { status: statut });
	}) as typeof fetch;
	return recu;
};

test("agir envoie l'action et rend les données de la réponse", async () => {
	const recu = repondre(200, { type: 'videos', donnees: [] });
	assert.deepEqual(await creerBanc().agir({ type: 'videos' }), []);
	assert.deepEqual(recu, [['/agir', { type: 'videos' }]]);
});

test("un refus 400 devient l'erreur de Régie", async () => {
	repondre(400, { code: 'pas_d_atelier', message: "Choisis d'abord un dossier.", reessayable: false });
	await assert.rejects(creerBanc().agir({ type: 'videos' }), { name: 'ErreurRegie', code: 'pas_d_atelier' });
});

test("un banc muet donne une erreur qu'on peut retenter", async () => {
	globalThis.fetch = (async () => { throw new TypeError('refusé'); }) as typeof fetch;
	await assert.rejects(creerBanc().agir({ type: 'videos' }), { code: 'interne', reessayable: true });
});

test('les gestes de la machine sont notés au banc et les médias restent sur la même adresse', async () => {
	const recu = repondre(200, null);
	const banc = creerBanc();
	const cible = { type: 'video', video: 'v1', chemin: 'video.mp4' } as const;
	await banc.montrer(cible);
	assert.deepEqual(recu, [['/geste', { geste: 'montrer', cible }]]);
	assert.equal(banc.media('m/abc'), '/m/abc');
	assert.equal(banc.adresseExport('t1'), '/export/t1');
});
