import assert from 'node:assert/strict';
import { test } from 'node:test';

// L'essai vaut pour l'heure de Paris, quelle que soit celle de l'ordinateur. Avant de charger les textes : ils la retiennent en s'ouvrant.
process.env.TZ = 'Europe/Paris';
const { ajouterJours, ajouterMois, deplacerAu, estJour, instantDe, jourVoisin, joursAffiches, debutDeSemaine } = await import('./jours.ts');
const { cleJour } = await import('./temps.ts');
const { suivreUsages } = await import('../langue/usages.ts');

test('un jour écrit de travers n’en est pas un', () => {
	for (const texte of ['2026-02-31', '2026-13-01', '2026-1-1', 'demain', '', null, '9999-01-01']) assert.equal(estJour(texte), false, String(texte));
	assert.equal(estJour('2028-02-29'), true);
});

test('un mois se montre en semaines entières, du lundi au dimanche', () => {
	const decembre = joursAffiches('2026-12-24', 'mois');
	assert.deepEqual([decembre[0], decembre.at(-1), decembre.length], ['2026-11-30', '2027-01-03', 35]);
	// Quatre semaines pile, puis six.
	assert.equal(joursAffiches('2027-02-10', 'mois').length, 28);
	assert.equal(joursAffiches('2027-05-10', 'mois').length, 42);
});

test('une semaine a sept jours, même quand l’heure change', () => {
	assert.deepEqual(joursAffiches('2027-03-28', 'semaine'), ['2027-03-22', '2027-03-23', '2027-03-24', '2027-03-25', '2027-03-26', '2027-03-27', '2027-03-28']);
	assert.equal(joursAffiches('2026-10-25', 'semaine').length, 7);
	assert.equal(ajouterJours('2027-03-27', 1), '2027-03-28');
	assert.equal(debutDeSemaine('2026-12-27'), '2026-12-21');
});

test('un mois plus loin, le 31 devient le dernier jour', () => {
	assert.equal(ajouterMois('2026-12-31', 2), '2027-02-28');
	assert.equal(ajouterMois('2026-01-15', -1), '2025-12-15');
});

test('les flèches vont d’un jour ou d’une semaine, les pages d’un mois', () => {
	assert.deepEqual(['ArrowLeft', 'ArrowDown', 'Home', 'End', 'PageDown', 'a'].map((touche) => jourVoisin('2026-12-31', touche)), ['2026-12-30', '2027-01-07', '2026-12-28', '2027-01-03', '2027-01-31', undefined]);
});

test('déplacer garde l’heure de la pendule de part et d’autre de l’heure d’été', () => {
	// 17 h 30 à Paris : 16 h 30 en temps universel l'hiver, 15 h 30 l'été.
	assert.equal(deplacerAu('2027-03-27T16:30:00Z', '2027-03-28'), '2027-03-28T15:30:00Z');
	assert.equal(deplacerAu('2027-03-28T15:30:00Z', '2027-03-26'), '2027-03-26T16:30:00Z');
});

test('minuit appartient au jour qui commence, à l’heure de l’ordinateur', () => {
	const minuit = instantDe('2026-12-25', '00:00')!;
	assert.equal(minuit, '2026-12-24T23:00:00Z');
	assert.equal(cleJour(minuit), '2026-12-25');
	assert.equal(cleJour(deplacerAu(minuit, '2027-07-01')!), '2027-07-01');
});

test('une heure que l’heure d’été saute n’existe pas ce jour-là', () => {
	assert.equal(instantDe('2027-03-28', '02:30'), null);
	assert.equal(instantDe('2027-03-28', '03:30'), '2027-03-28T01:30:00Z');
	assert.equal(instantDe('2026-10-25', '02:30'), '2026-10-25T00:30:00Z');
});

test('déplacer à une heure que l’heure d’été saute ne se fait pas : elle glisserait d’une heure sans le dire', () => {
	assert.equal(deplacerAu('2027-03-27T01:30:00Z', '2027-03-28'), null);
	assert.equal(deplacerAu('2027-03-27T00:30:00Z', '2027-03-28'), '2027-03-28T00:30:00Z');
});

test('la semaine commence le jour choisi : calendrier, Début et Fin', () => {
	for (const [premier_jour, attendu] of [['dimanche', '2026-12-20'], ['samedi', '2026-12-19'], ['lundi', '2026-12-21']] as const) {
		suivreUsages({ premier_jour, format_heure: 'selon_la_langue' });
		assert.equal(debutDeSemaine('2026-12-24'), attendu);
		assert.equal(jourVoisin('2026-12-24', 'Home'), attendu);
		assert.equal(jourVoisin('2026-12-24', 'End'), ajouterJours(attendu, 6));
		assert.equal(joursAffiches('2026-12-24', 'semaine')[0], attendu);
	}
	suivreUsages({ premier_jour: 'selon_la_langue', format_heure: 'selon_la_langue' });
});
