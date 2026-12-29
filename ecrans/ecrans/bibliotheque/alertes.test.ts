import assert from 'node:assert/strict';
import { test } from 'node:test';
import type { Alerte } from '../../plateforme/contrat/Alerte.ts';
import { ALERTES } from '../../textes/bibliotheque.ts';
import { aCompleter, parGravite } from './alertes.ts';

const TOUTES: Alerte[] = [
	{ type: 'content_id' }, { type: 'credit_incomplet' }, { type: 'sans_preuve' }, { type: 'non_commercial' }, { type: 'modification_interdite' },
	{ type: 'expire_bientot', le: '2027-01-06', jours: 12 }, { type: 'licence_a_completer' }, { type: 'expiree', le: '2026-01-06' }, { type: 'reclamation_ouverte' }, { type: 'fichier_absent' },
];

test('la plus grave d’abord : ce qui empêche de s’en servir, puis ce que la licence interdit, puis ce qu’il reste à noter', () => {
	assert.deepEqual(parGravite(TOUTES).map(({ type }) => type), [
		'fichier_absent', 'reclamation_ouverte', 'expiree', 'licence_a_completer', 'expire_bientot',
		'modification_interdite', 'non_commercial', 'sans_preuve', 'credit_incomplet', 'content_id',
	]);
	assert.equal(TOUTES[0].type, 'content_id', 'la liste reçue ne bouge pas');
});

test('les dix alertes ont chacune leur nom et leur phrase', () => {
	const noms = new Set(TOUTES.map((alerte) => ALERTES[alerte.type](alerte as never).nom));
	const phrases = new Set(TOUTES.map((alerte) => ALERTES[alerte.type](alerte as never).phrase));
	assert.equal(noms.size, 10);
	assert.equal(phrases.size, 10);
});

test('une licence qui finit : aujourd’hui, demain, dans douze jours', () => {
	const nom = (jours: number) => ALERTES.expire_bientot({ type: 'expire_bientot', le: '2027-01-06', jours }).nom;
	assert.deepEqual([0, 1, 12].map(nom), ["Expire aujourd'hui", 'Expire demain', 'Expire dans 12 jours']);
});

const nu = { rayon: 'musique' as const, licence: null, auteur: '', lien: '', preuves: [] };
test('ce qui manque se propose dans l’ordre : licence, auteur, source, preuve', () => {
	assert.deepEqual(aCompleter(nu, [{ type: 'licence_a_completer' }]), ['licence', 'auteur', 'lien', 'preuve']);
	assert.deepEqual(aCompleter({ ...nu, auteur: 'Atelier Nord' }, [{ type: 'licence_a_completer' }]), ['licence', 'lien', 'preuve']);
});

test('une fois la licence notée, seul ce qu’elle demande se propose encore', () => {
	const notee = { ...nu, licence: { licence: 'cc_by' as const, version_cc: '4.0' as const, precision: '', fin: null } };
	assert.deepEqual(aCompleter(notee, [{ type: 'credit_incomplet' }]), ['auteur', 'lien']);
	assert.deepEqual(aCompleter(notee, [{ type: 'sans_preuve' }]), ['preuve']);
	assert.deepEqual(aCompleter(notee, [{ type: 'content_id' }]), []);
});

test('une voix sans licence ne réclame rien ; avec une licence, elle suit la règle des autres', () => {
	const voix = { ...nu, rayon: 'voix' as const };
	assert.deepEqual(aCompleter(voix, []), []);
	assert.deepEqual(aCompleter({ ...voix, licence: { licence: 'cc_by' as const, version_cc: '4.0' as const, precision: '', fin: null } }, [{ type: 'credit_incomplet' }]), ['auteur', 'lien']);
});
