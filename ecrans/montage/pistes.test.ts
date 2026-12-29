// Les gestes de l'écran Musique, sur les pistes d'un montage : ils tombent sur les images et gardent la sorte de chaque piste.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { ajouter, couper, deplacer, rogner, trouver, type Cadre } from '../ecrans/video/pistes/montage.ts';
import { tirer } from '../ecrans/video/pistes/tirer.ts';
import type { Montage } from '../plateforme/contrat/Montage.ts';
import type { PisteMontage } from '../plateforme/contrat/PisteMontage.ts';
import { dureeMesuree } from './temps.ts';
import { vecteurs } from './vecteurs.ts';

const { avant } = vecteurs<{ avant: Montage }>('vecteurs-changer.json');
const { pistes } = avant;
const cadre: Cadre<PisteMontage> = { dureeS: 15, dureeDe: dureeMesuree(avant), pas: 1 / 30, partiesMax: 4, pistesMax: 4, pisteNeuve: (id) => ({ id, sorte: 'bruitage', coupee: false, parties: [] }) };
const image = (t: number) => Math.abs(t * 30 - Math.round(t * 30)) < 1e-4;

test('une piste neuve a sa sorte, et les places tombent sur une image', () => {
	const deplace = deplacer(pistes, 'v', 7.02, 0, cadre);
	assert.ok(typeof deplace !== 'string');
	assert.deepEqual(deplace.pistes.map(({ sorte }) => sorte), ['voix', 'musique', 'bruitage']);
	assert.ok(image(trouver(deplace.pistes, 'v')!.partie.debut_s));
	const deux = ajouter(pistes, 'pas', 7.02, cadre, 'n');
	assert.ok(typeof deux !== 'string');
	assert.equal(deux.pistes.at(-1)!.sorte, 'bruitage');
	assert.ok(image(trouver(deux.pistes, 'n')!.partie.debut_s));
	const coupes = couper(pistes, 'm', 6.51, cadre, 'n');
	assert.ok(typeof coupes !== 'string');
	assert.ok(image(trouver(coupes.pistes, 'n')!.partie.debut_s));
	assert.equal(rogner(pistes, 'v', 'fin', 0, { ...cadre, pas: 1 / 24 }).pistes[0].parties[0].duree_s, 0.125, 'trois images à 24, pas 0,1 s');
});

test('les bornes viennent du cadre', () => {
	assert.equal(couper(pistes, 'm', 6, { ...cadre, partiesMax: 3 }), 'trop_de_morceaux');
	assert.equal(ajouter(pistes, 'pas', 7, { ...cadre, pistesMax: 3 }), 'trop_de_pistes');
	const tire = tirer(pistes, 'b', { prise: 'corps', deltaS: 0.51, versPiste: 2, idPiste: 'x', lectureS: 0, seuilS: 0 }, cadre);
	assert.ok(typeof tire !== 'string' && image(trouver(tire.pistes, 'b')!.partie.debut_s));
});
