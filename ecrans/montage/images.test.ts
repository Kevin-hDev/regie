import assert from 'node:assert/strict';
import { test } from 'node:test';
import { atelier, attendre, montageDe, rienNeReste } from './atelierImages.ts';

test('dix sauts d’un coup : la dernière image demandée reste, et les autres sont fermées', async () => {
	const lieu = atelier(montageDe('a', 'b'));
	for (let n = 0; n < 10; n++) lieu.viser(n * 6);
	await attendre();
	assert.equal(lieu.peintes.at(-1), 'plan-1 b 54');
	assert.deepEqual(lieu.lues, ['a', 'b'], 'le premier saut, puis le dernier : ceux du milieu ne sont pas lus');
	assert.equal(lieu.vivantes.size, 1);
	lieu.fermer();
	await attendre();
	rienNeReste(lieu);
	assert.deepEqual(lieu.erreurs, []);
});

test('fermer pendant une ouverture ou une lecture ne laisse rien ouvert, et ne se plaint pas', async () => {
	for (const geste of ['viser', 'suivre'] as const) for (const media of ['a', 'coupe']) for (const retenir of [true, false]) {
		const lieu = atelier(montageDe(media, 'b'), retenir);
		lieu[geste](3);
		// Assez pour que l'image soit demandée, pas assez pour qu'elle arrive.
		for (let i = 0; !retenir && i < 5; i++) await Promise.resolve();
		if (!retenir && geste === 'viser') assert.deepEqual(lieu.lues, [media]);
		lieu.fermer();
		lieu.laisser();
		await attendre();
		rienNeReste(lieu);
		assert.deepEqual([lieu.erreurs, lieu.peintes.length], [[], 0]);
	}
});

test('en lecture, chaque image passe une fois, la coupe est prête, et la mémoire reste bornée', async () => {
	const lieu = atelier(montageDe('a', 'b', 'photo', 'd', 'e'));
	lieu.viser(0);
	await attendre();
	// À la coupe, un seul passage : l'image doit déjà être là.
	for (let n = 0; n < 150; n++) { lieu.suivre(n); await attendre(); if (n === 0 || n % 30 !== 0) lieu.suivre(n); }
	const attendues = Array.from({ length: 150 }, (_, n) => { const rang = Math.floor(n / 30); return rang === 2 ? 'plan-2 photo' : `plan-${rang} ${'ab de'[rang]} ${n}`; });
	assert.deepEqual(lieu.peintes, ['plan-0 a 0', ...new Set(attendues)]);
	const { medias, images: plus } = lieu.maxima();
	assert.ok(medias <= 5, `${medias} médias ouverts`);
	assert.ok(plus <= 6, `${plus} images gardées`);
	lieu.fermer();
	await attendre();
	rienNeReste(lieu);
});

test('en retard, la lecture saute les images dépassées', async () => {
	const lieu = atelier(montageDe('a'));
	lieu.suivre(0);
	await attendre();
	lieu.suivre(20);
	await attendre();
	lieu.suivre(20);
	assert.equal(lieu.peintes.at(-1), 'plan-0 a 20');
	assert.ok(lieu.decodees.length < 10, `${lieu.decodees.length} images décodées`);
	lieu.fermer();
});

test('changer un plan repeint sans relire son image ; en lecture, son flux continue', async () => {
	const montage = montageDe('a', 'b');
	const lieu = atelier(montage);
	lieu.viser(5);
	await attendre();
	const zoom = (de: number) => ({ ...lieu.regarde, montage: { ...montage, plans: montage.plans.map((plan) => ({ ...plan, cadrage: { ...plan.cadrage, zoom: de } })) } });
	lieu.changer(zoom(2));
	lieu.viser(5);
	await attendre();
	assert.deepEqual([lieu.peintes, lieu.lues], [['plan-0 a 5', 'plan-0 a 5'], ['a']]);
	lieu.suivre(5);
	await attendre();
	lieu.suivre(6);
	await attendre();
	lieu.changer(zoom(3));
	lieu.suivre(7);
	await attendre();
	lieu.suivre(8);
	assert.deepEqual(lieu.peintes.slice(-3), ['plan-0 a 6', 'plan-0 a 7', 'plan-0 a 8']);
	// Coupé en deux, tout change de place : ce qui ne sert plus se ferme.
	lieu.changer({ ...lieu.regarde, montage: montageDe('c') });
	lieu.suivre(8);
	await attendre();
	lieu.suivre(8);
	assert.equal(lieu.peintes.at(-1), 'plan-0 c 8');
	// Une autre cadence au même endroit : le rang 9 n'est plus le même instant.
	lieu.changer({ ...lieu.regarde, montage: { ...montageDe('c'), format: { ...montage.format, images_par_s: 60 } } });
	lieu.suivre(20);
	await attendre();
	lieu.suivre(20);
	assert.equal(lieu.peintes.at(-1), 'plan-0 c 10');
	lieu.fermer();
	await attendre();
	rienNeReste(lieu);
});

test('un saut encore en route ne se peint pas sur la lecture, et changer le plan suivant ne ferme pas celui qu’on lit', async () => {
	const lieu = atelier(montageDe('a', 'b'));
	lieu.viser(3);
	for (let i = 0; i < 5; i++) await Promise.resolve();
	lieu.suivre(10);
	await attendre();
	assert.deepEqual([lieu.lues, lieu.peintes, lieu.vivantes.size > 0], [['a'], [], true]);
	for (const suivant of ['c', 'd', 'e', 'f', 'g', 'h', 'i']) {
		lieu.changer({ ...lieu.regarde, montage: montageDe('a', suivant) });
		lieu.suivre(11);
		await attendre();
		assert.ok(lieu.ouverts.has('a') && lieu.ouverts.has(suivant) && lieu.ouverts.size <= 6);
	}
	lieu.fermer();
	await attendre();
	rienNeReste(lieu);
});

test('la même photo sur deux plans se repeint au changement de plan : chacun a son cadrage', async () => {
	const lieu = atelier(montageDe('photo', 'photo'));
	lieu.viser(0);
	await attendre();
	lieu.viser(35);
	await attendre();
	assert.deepEqual(lieu.peintes, ['plan-0 photo', 'plan-1 photo']);
	lieu.fermer();
	await attendre();
	rienNeReste(lieu);
});

test('une photo oubliée pendant la lecture se relit quand on y revient', async () => {
	const lieu = atelier(montageDe('photo', 'b', 'c', 'd', 'e', 'f', 'g', 'h'));
	lieu.viser(0);
	await attendre();
	for (let n = 0; n < 240; n += 10) { lieu.suivre(n); await attendre(); }
	assert.ok(!lieu.ouverts.has('photo'));
	lieu.viser(0);
	await attendre();
	assert.deepEqual([lieu.peintes.at(-1), lieu.erreurs], ['plan-0 photo', []]);
	lieu.fermer();
	await attendre();
	rienNeReste(lieu);
});

test('un média illisible se dit, une fois par essai ; sans adresse, il reste le fond', async () => {
	const lieu = atelier(montageDe('casse', 'absent'));
	lieu.viser(0);
	await attendre();
	lieu.suivre(0);
	await attendre();
	lieu.suivre(1);
	assert.deepEqual([lieu.erreurs.length, lieu.ouvertures], [2, ['casse', 'casse']]);
	lieu.viser(35);
	assert.deepEqual(lieu.peintes, ['fond']);
	lieu.fermer();
	await attendre();
	rienNeReste(lieu);
});
