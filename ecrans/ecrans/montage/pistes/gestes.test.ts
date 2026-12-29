import assert from 'node:assert/strict';
import { test } from 'node:test';
import type { ChangementMontage } from '../../../plateforme/contrat/ChangementMontage.ts';
import type { Montage } from '../../../plateforme/contrat/Montage.ts';
import { MONTAGE_NEUTRE } from '../../../montage/neutre.ts';
import { aVitesse, reglerPlan } from '../reglages/regler.ts';
import { appliquer } from '../../../montage/appliquer.ts';
import { detacher } from '../menuPlan.ts';
import { cibleDe, couperIci, couperPartout, deplacer, dupliquer, enlever, sousLeTrait, supprimer, voisin, type Voulu } from './gestes.ts';
import { montageJoue, pisteJouee, planJoue, sonJoue } from './montageJoue.ts';

const montage = montageJoue({ pistes: [pisteJouee('v', 'voix', sonJoue('voix1', 1, 2)), pisteJouee('mu', 'musique', sonJoue('mus1', 0, 5), sonJoue('mus2', 6, null)), pisteJouee('mu2', 'musique', sonJoue('mus3', 0, 1))] });
/** Ce que le montage devient une fois le geste accepté. */
function fait(voulu: Voulu | string, de: Montage = montage): Montage {
	assert.ok(typeof voulu !== 'string', `${voulu}`);
	const apres = appliquer(de, true, voulu.changements);
	assert.ok(typeof apres !== 'string', `${apres}`);
	return apres;
}
const plans = ({ plans: tous }: Montage) => tous.map(({ id, debut_s, duree_s }) => [id, debut_s, duree_s]);
const son = (de: Montage, id: string) => { const cible = cibleDe(de, id); assert.ok(cible?.genre === 'son'); return cible; };

test('l’outil vise le choisi quand le trait est dessus, sinon le plan sous le trait', () => {
	assert.equal(sousLeTrait(montage, 'mus1', 2)?.id, 'mus1');
	assert.equal(sousLeTrait(montage, 'mus1', 5.5)?.id, 'b');
	assert.equal(sousLeTrait(montage, null, 4)?.id, 'b');
	assert.equal(sousLeTrait(montage, null, 15), null);
});

test('couper ici : le morceau de droite est choisi', () => {
	const coupe = couperIci(montage, null, 6, 'neuf');
	assert.deepEqual(plans(fait(coupe)), [['a', 0, 4], ['b', 4, 2], ['neuf', 6, 4], ['c', 0, 5]]);
	assert.ok(typeof coupe !== 'string' && coupe.choisi === 'neuf');
	const son2 = fait(couperIci(montage, 'mus1', 2, 'neuf'));
	assert.deepEqual([son(son2, 'mus1').finS, son(son2, 'neuf').debutS, son(son2, 'neuf').finS], [2, 2, 5]);
});

test('à moins de 0,1 s d’un bord, dans un fondu ou hors du montage, rien ne se coupe', () => {
	assert.equal(couperIci(montage, null, 4.05), 'trop_pres_du_bord');
	assert.equal(couperIci(montage, 'mus1', 0.05), 'trop_pres_du_bord');
	assert.equal(couperIci(montage, null, 15), 'rien_dessous');
	const enFondu = montageJoue({ pistes: [pisteJouee('mu', 'musique', sonJoue('f', 0, 10, { fondu_fin_s: 3 }))] });
	assert.equal(couperIci(enFondu, 'f', 8), 'dans_un_fondu');
});

test('couper partout : tout ce qui est sous le trait et peut se couper', () => {
	let rang = 0;
	const apres = fait(couperPartout(montage, 2, () => `n${rang++}`));
	assert.deepEqual(plans(apres).map(([id]) => id), ['a', 'n0', 'b', 'c']);
	assert.deepEqual(apres.pistes.map(({ parties }) => parties.length), [2, 3, 1]);
	assert.equal(couperPartout(montage, 15), 'rien_dessous');
	// Le plan est trop près du bord ; la musique, elle, se coupe.
	assert.equal(fait(couperPartout(montage, 4.05)).plans.length, 3);
});

test('enlever ce qui est avant : le trait suit l’image', () => {
	const voulu = enlever(montage, null, 6, 'avant');
	assert.deepEqual(plans(fait(voulu)), [['a', 0, 4], ['b', 6, 4], ['c', 0, 5]]);
	assert.ok(typeof voulu !== 'string' && voulu.instantS === 4);
	assert.equal(enlever(montage, null, 4, 'avant'), 'trop_pres_du_bord');
});

test('enlever ce qui est après', () => {
	const voulu = enlever(montage, null, 6, 'apres');
	assert.deepEqual(plans(fait(voulu)), [['a', 0, 4], ['b', 4, 2], ['c', 0, 5]]);
	assert.ok(typeof voulu !== 'string' && voulu.instantS === undefined);
	assert.equal(enlever(montage, null, 4, 'apres'), 'trop_pres_du_bord');
	const surUnSon = fait(enlever(montage, 'mus1', 2, 'avant'));
	assert.deepEqual([son(surUnSon, 'mus1').debutS, son(surUnSon, 'mus1').son.depart_s, son(surUnSon, 'mus1').finS], [2, 2, 5]);
});

test('dupliquer pose la copie juste après, et la choisit', () => {
	const voulu = dupliquer(montage, 'a', 0, 'neuf');
	assert.deepEqual(plans(fait(voulu)).map(([id]) => id), ['a', 'neuf', 'b', 'c']);
	assert.equal(son(fait(dupliquer(montage, 'voix1', 0, 'neuf')), 'neuf').debutS, 3);
	assert.equal(dupliquer(montage, null, 0), 'choisir_dabord');
});

test('supprimer, et celui qui prend le clavier', () => {
	assert.deepEqual(plans(fait(supprimer(montage, 'b'))).map(([id]) => id), ['a', 'c']);
	assert.equal(fait(supprimer(montage, 'mus3')).pistes.length, 2);
	assert.deepEqual([voisin(montage, 'a'), voisin(montage, 'c'), voisin(montage, 'mus2'), voisin(montage, 'voix1')], ['b', 'b', 'mus1', 'a']);
	assert.equal(supprimer(montage, 'parti'), 'choisir_dabord');
});

test('au clavier : un plan change de rang, un son avance d’une image ou change de piste', () => {
	const un = deplacer(montage, montage, 'a', 1, 0);
	assert.deepEqual(plans(fait(un)).map(([id]) => id), ['b', 'a', 'c']);
	// La touche reste tenue : le rang d'après part de ce qu'on voit, et se dit au montage d'avant.
	const deux = deplacer(montage, fait(un), 'a', 5, 0);
	assert.deepEqual(plans(fait(deux)).map(([id]) => id), ['b', 'c', 'a']);
	assert.deepEqual(deplacer(montage, montage, 'c', 1, 0), { geste: 'deplacer', changements: [], choisi: 'c' });
	assert.equal(son(fait(deplacer(montage, montage, 'voix1', 5, 0)), 'voix1').son.debut_s, 1 + 5 / 30);
	const descendu = fait(deplacer(montage, montage, 'mus2', 0, 1));
	assert.equal(son(descendu, 'mus2').piste, 'mu2');
	const enBas = fait(deplacer(montage, descendu, 'mus2', 0, 1));
	assert.equal(enBas.pistes.filter(({ sorte }) => sorte === 'musique').length, 3);
	assert.deepEqual(deplacer(montage, montage, 'mus1', 0, -1), { geste: 'deplacer', changements: [], choisi: 'mus1' });
});

test('détacher le son : le plan se tait, le même son se pose à la même place, sur une piste de voix libre', () => {
	const apres = fait(detacher(montage, 'b', ['s', 'p']));
	assert.equal(apres.plans[1].muet, true);
	const { son: pose, piste, debutS, finS } = son(apres, 's');
	assert.deepEqual([piste, debutS, finS, pose.depart_s, pose.volume, pose.morceau], ['v', 4, 10, 4, 0, 'm']);
	// La piste de voix est prise à cet endroit : une neuve.
	assert.equal(son(fait(detacher(montage, 'a', ['s', 'p'])), 's').piste, 'p');
	assert.equal(detacher(apres, 'b'), 'deja_muet');
	assert.equal(detacher(montage, 'c'), 'sans_son');
	assert.equal(detacher(montageJoue({ plans: [planJoue('x', 'muet')] }), 'x'), 'sans_son');
});

test('couper partout : les textes superposés gardent leur ordre, chaque moitié avec la sienne', () => {
	const pose = (id: string, debut_s: number, duree_s: number) => ({ id, debut_s, duree_s, x: 0, y: 0, rotation: 0, opacite: 1, arrivee: 'aucune' as const, depart: 'aucune' as const, contenu: { sorte: 'texte' as const, texte: id, style: MONTAGE_NEUTRE.sous_titres.style } });
	const avec = { ...montage, dessus: [pose('d1', 0, 4), pose('d2', 0, 4), pose('u', 2, 2), pose('d3', 0, 4)] };
	let rang = 0;
	const apres = fait(couperPartout(avec, 2, () => `n${rang++}`), avec);
	// Le plan prend n0, le son n1 et n2 ; les textes, les suivants. « u » commence sous le trait : il ne se coupe pas.
	assert.deepEqual(apres.dessus.map(({ debut_s, contenu }) => `${contenu.sorte === 'texte' ? contenu.texte : ''}${debut_s === 0 ? '' : '+'}`), ['d1', 'd1+', 'd2', 'd2+', 'u+', 'd3', 'd3+']);
});

test('dupliquer un plan : la transition suit la copie, qui touche désormais le plan suivant', () => {
	const fondu = { sorte: 'fondu' as const, duree_s: 0.5 };
	const avec = { ...montage, plans: montage.plans.map((plan) => (plan.id === 'a' ? { ...plan, transition: fondu } : plan)) };
	const apres = fait(dupliquer(avec, 'a', 0, 'neuf'), avec);
	assert.deepEqual(apres.plans.slice(0, 2).map(({ id, transition }) => [id, transition]), [['a', null], ['neuf', fondu]]);
});

test('une autre vitesse : la courbe de volume reste sur les mêmes images', () => {
	const avec = { ...montage, plans: montage.plans.map((plan) => (plan.id === 'a' ? { ...plan, volume: [{ t: 1, db: 0 }, { t: 3, db: -12 }] } : plan)) };
	const [change] = reglerPlan('a', aVitesse(2))(avec) as ChangementMontage[];
	assert.ok(change.quoi === 'poser_plan');
	assert.deepEqual([change.plan.duree_s, change.plan.volume], [2, [{ t: 0.5, db: 0 }, { t: 1.5, db: -12 }]]);
	// 0,92 × 1,25 fait 1,1500000000000001 : le moteur lirait 1,15, et compterait une image de moins à 50 images par seconde.
	assert.equal(aVitesse(1)({ ...montage.plans[0], vitesse: 1.25, duree_s: 0.92 }).duree_s, 1.15);
});

test('détacher le son d’un plan accéléré est refusé : une voix ne se joue qu’à la vitesse 1', () => {
	const avec = { ...montage, plans: montage.plans.map((plan) => ({ ...plan, vitesse: 2 })) };
	assert.equal(detacher(avec, 'b'), 'vitesse');
});
