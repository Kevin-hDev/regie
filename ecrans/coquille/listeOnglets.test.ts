import assert from 'node:assert/strict';
import { test } from 'node:test';
import { ACCUEIL, LONGUEUR_MAX, ONGLETS_MAX, PASSE_MAX, aRetenir, avancer, deplacer, fermer, naviguer, ouvrir, ranger, reculer, relire, voisinDe, type Etat } from './listeOnglets.ts';

const neuf = (...adresses: string[]): Etat => adresses.slice(1).reduce((etat, adresse) => ouvrir(etat, adresse, null, true)!, relire({}, adresses[0] ?? ACCUEIL, null));
const adresses = ({ onglets }: Etat) => onglets.map(({ adresse }) => adresse);
const choisi = ({ onglets, choisi: id }: Etat) => onglets.find((un) => un.id === id)!;
const relu = (onglets: unknown, choisi: unknown = 0, presente = '') => relire({ version: 1, onglets, choisi }, presente, null);

test('on ouvre à la fin, jusqu’à vingt, puis plus rien', () => {
	let etat = neuf('#/calendrier');
	etat = ouvrir(etat, '#/idees', 'cuisine', false)!;
	assert.deepEqual([adresses(etat), choisi(etat).adresse, etat.onglets[1].dossier], [['#/calendrier', '#/idees'], '#/calendrier', 'cuisine']);
	while (etat.onglets.length < ONGLETS_MAX) etat = ouvrir(etat, ACCUEIL, null, true)!;
	assert.equal(etat.choisi, etat.onglets[19].id);
	assert.equal(ouvrir(etat, ACCUEIL, null, true), null);
	assert.equal(new Set(etat.onglets.map(({ id }) => id)).size, 20);
});

test('fermer laisse la place à celui de droite, sinon à celui de gauche, et jamais au dernier', () => {
	let etat = neuf('#/un', '#/deux', '#/trois', '#/quatre');
	etat = { ...etat, choisi: etat.onglets[1].id };
	etat = fermer(etat, etat.onglets[1].id)!;
	assert.deepEqual([adresses(etat), choisi(etat).adresse], [['#/un', '#/trois', '#/quatre'], '#/trois']);
	etat = fermer(etat, etat.onglets[0].id)!;
	assert.equal(choisi(etat).adresse, '#/trois', 'en fermer un autre ne change pas celui qu’on regarde');
	etat = { ...etat, choisi: etat.onglets[1].id };
	etat = fermer(etat, etat.onglets[1].id)!;
	assert.deepEqual([adresses(etat), choisi(etat).adresse], [['#/trois'], '#/trois']);
	assert.equal(fermer(etat, etat.choisi), null);
	assert.equal(fermer(neuf('#/un', '#/deux'), 'inconnu')!.onglets.length, 2);
});

test('chaque onglet a son passé, et il ne sort jamais du sien', () => {
	let etat = naviguer(naviguer(neuf('#/un'), '#/deux'), '#/trois');
	etat = ouvrir(etat, '#/autre', null, true)!;
	assert.equal(reculer(etat), null);
	assert.equal(avancer(etat), null);
	etat = naviguer(etat, '#/suite');
	etat = reculer(etat)!;
	assert.deepEqual([choisi(etat).adresse, reculer(etat)], ['#/autre', null]);
	assert.equal(choisi(avancer(etat)!).adresse, '#/suite');
	etat = reculer({ ...etat, choisi: etat.onglets[0].id })!;
	assert.equal(choisi(etat).adresse, '#/deux');
	assert.equal(avancer(naviguer(etat, '#/ailleurs')), null, 'une page nouvelle efface la suite');
});

test('un réglage noté dans l’adresse n’ajoute pas de pas, et le retour le retrouve', () => {
	let etat = deplacer(neuf('#/recherche'), '#/recherche?q=pain');
	assert.equal(reculer(etat), null);
	etat = reculer(naviguer(etat, '#/video/v1'))!;
	assert.equal(choisi(etat).adresse, '#/recherche?q=pain');
	assert.equal(deplacer(etat, '#/recherche?q=pain'), etat);
});

test('le passé garde cinquante pages', () => {
	let etat = neuf('#/0');
	for (let rang = 1; rang <= 80; rang += 1) etat = naviguer(etat, `#/${rang}`);
	let pas = 0;
	for (let avant = reculer(etat); avant !== null; avant = reculer(avant)) { etat = avant; pas += 1; }
	assert.deepEqual([pas, choisi(etat).adresse], [PASSE_MAX, '#/30']);
	assert.equal(PASSE_MAX, 50);
});

test('ranger change la place d’un onglet, sans changer celui qu’on regarde', () => {
	const etat = neuf('#/un', '#/deux', '#/trois');
	const [un, , trois] = etat.onglets;
	assert.deepEqual([adresses(ranger(etat, un.id, 1)), adresses(ranger(etat, un.id, 2)), adresses(ranger(etat, trois.id, 0))], [['#/deux', '#/un', '#/trois'], ['#/deux', '#/trois', '#/un'], ['#/trois', '#/un', '#/deux']]);
	assert.equal(ranger(etat, un.id, 2).choisi, etat.choisi);
	assert.deepEqual([adresses(ranger(etat, trois.id, -4)), adresses(ranger(etat, un.id, 99))], [['#/trois', '#/un', '#/deux'], ['#/deux', '#/trois', '#/un']], 'au-delà des bouts, il s’arrête au bout');
	assert.equal(ranger(etat, 'fermé', 0), etat);
});

test('le voisin fait le tour', () => {
	const etat = neuf('#/un', '#/deux', '#/trois');
	assert.equal(voisinDe(etat, 1), etat.onglets[0].id);
	assert.equal(voisinDe(etat, -1), etat.onglets[1].id);
	const seul = neuf('#/un');
	assert.deepEqual([voisinDe(seul, 1), voisinDe(seul, -1)], [seul.choisi, seul.choisi]);
});

test('ce qu’on retient se relit : adresses, dossiers et onglet choisi, sans le passé', () => {
	let etat = naviguer(ouvrir(neuf('#/un'), '#/deux', 'jardin', true)!, '#/trois');
	const garde = JSON.parse(JSON.stringify(aRetenir(etat))) as Record<string, unknown>;
	assert.deepEqual(garde, { version: 1, onglets: [{ adresse: '#/un', dossier: null }, { adresse: '#/trois', dossier: 'jardin' }], choisi: 1 });
	etat = relire(garde, '', 'ancien');
	assert.deepEqual([adresses(etat), choisi(etat).dossier, reculer(etat)], [['#/un', '#/trois'], 'jardin', null]);
	assert.deepEqual(adresses(relire(garde, '#/idees', null)), ['#/un', '#/idees'], 'une adresse déjà là l’emporte pour l’onglet choisi');
});

test('rien de retenu : un seul onglet, sur l’accueil, avec le dossier choisi avant les onglets', () => {
	const etat = relire({}, '', 'cuisine');
	assert.deepEqual([adresses(etat), choisi(etat).dossier], [[ACCUEIL], 'cuisine']);
});

test('une liste abîmée se lit sans casser, et une adresse étrangère n’entre pas', () => {
	for (const abimee of [null, 'texte', 12, {}, [], [null], [{}], [{ adresse: 3 }], [{ adresse: 'javascript:alert(1)' }], [{ adresse: 'https://exemple.fr/#/un' }], [{ adresse: '#un' }], [{ adresse: '' }], [{ adresse: `#/${'a'.repeat(LONGUEUR_MAX)}` }]]) assert.deepEqual(adresses(relu(abimee)), [ACCUEIL], JSON.stringify(abimee)?.slice(0, 60));
	assert.deepEqual(adresses(relire({ version: 2, onglets: [{ adresse: '#/un', dossier: null }], choisi: 0 }, '', null)), [ACCUEIL]);
	const melee = relu([{ adresse: '#/un', dossier: 4 }, { adresse: 'javascript:alert(1)' }, { adresse: '#/deux', dossier: 'jardin' }], 2);
	assert.deepEqual([adresses(melee), melee.onglets.map(({ dossier }) => dossier), choisi(melee).adresse], [['#/un', '#/deux'], [null, 'jardin'], '#/deux'], 'l’onglet choisi reste le bon quand un autre est écarté');
	for (const faux of [-1, 9, 0.5, '1', null]) assert.equal(choisi(relu([{ adresse: '#/un' }, { adresse: '#/deux' }], faux)).adresse, '#/un');
});

test('trois cents onglets retenus : les vingt premiers, et celui qu’on regardait', () => {
	const lus = Array.from({ length: 300 }, (_, rang) => ({ adresse: `#/${rang}`, dossier: null }));
	assert.deepEqual([relu(lus, 7).onglets.length, choisi(relu(lus, 7)).adresse, choisi(relu(lus, 250)).adresse], [20, '#/7', '#/0']);
});
