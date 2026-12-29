// Les sous-titres qu'on voit : ceux des sons qu'on entend, en temps du montage. La même règle que
// `crates/commandes/src/montages/sous_titres.rs`, essayée sur les mêmes valeurs.
import type { Id } from '../plateforme/contrat/Id.ts';
import type { Montage } from '../plateforme/contrat/Montage.ts';
import type { MotDit } from '../plateforme/contrat/MotDit.ts';
import type { Phrase } from '../plateforme/contrat/Phrase.ts';
import { finDe, pistesEntendues } from '../son/mixage.ts';
import { bords, dureeDe, dureeMesuree, instantDe } from './temps.ts';

/** Les mots vus, à leur place dans la phrase écrite : le rang du premier, et les instants du média entre lesquels ils se récrivent. */
export type PlaceDesMots = { rang: number; nombre: number; debut_s: number; fin_s: number };
export type PhraseVue = { media: Id; id: Id; debut_s: number; fin_s: number; mots: MotDit[]; ecrits: PlaceDesMots };

/** Un bout de média qu'on entend, de `depart_s` dans ce média, à `place_s` dans le montage. */
type Passage = { media: Id; place_s: number; duree_s: number; depart_s: number; vitesse: number };

/** Dans l'ordre où elles commencent. Un média entendu deux fois donne deux fois ses phrases. */
export function phrasesVues(montage: Montage): PhraseVue[] {
	const phrases = new Map(montage.sous_titres.medias.map((un) => [un.media, un.phrases]));
	if (phrases.size === 0) return [];
	return passages(montage).flatMap((passage) => (phrases.get(passage.media) ?? []).flatMap((phrase) => vue(passage, phrase))).sort((a, b) => a.debut_s - b.debut_s);
}

/** Quand deux phrases se croisent, la dernière commencée. */
export const phraseA = (vues: PhraseVue[], t: number): PhraseVue | null => vues.findLast(({ debut_s, fin_s }) => debut_s <= t && t < fin_s) ?? null;

function passages(montage: Montage): Passage[] {
	const { plans, plans_muets, pistes, format: { images_par_s: ips } } = montage;
	const [places, mesuree] = [bords(plans, ips), dureeMesuree(montage)];
	const dureeS = dureeDe(montage, mesuree);
	const desPlans = plans.map(({ media, muet, debut_s: depart_s, duree_s, vitesse }, rang) => ({ muet, media, place_s: instantDe(places[rang], ips), duree_s, depart_s, vitesse }));
	return [
		plans_muets ? [] : desPlans.filter(({ muet }) => !muet),
		...pistesEntendues(pistes).map(({ parties }) => parties.map((son) => ({ media: son.morceau, place_s: son.debut_s, duree_s: finDe(son, mesuree(son.morceau), dureeS) - son.debut_s, depart_s: son.depart_s, vitesse: son.vitesse }))),
	].flatMap((rangee) => recoller(rangee, 0.5 / ips));
}

/** Les deux moitiés d'une coupe n'en font qu'un : sinon une phrase coupée se lirait en deux fois. */
function recoller(rangee: Passage[], demiImageS: number): Passage[] {
	const rendus: Passage[] = [];
	for (const passage of rangee) {
		const avant = rendus.at(-1);
		const seSuivent = avant !== undefined && avant.media === passage.media && avant.vitesse === passage.vitesse
			&& Math.abs(avant.place_s + avant.duree_s - passage.place_s) <= demiImageS
			&& Math.abs(avant.depart_s + avant.duree_s * avant.vitesse - passage.depart_s) <= demiImageS;
		if (seSuivent) rendus[rendus.length - 1] = { ...avant, duree_s: passage.place_s + passage.duree_s - avant.place_s };
		else rendus.push(passage);
	}
	return rendus;
}

/** Les mots dont le milieu est dans le passage : un mot coupé en deux ne se lit que d'un côté. */
function vue({ media, place_s, duree_s, depart_s, vitesse }: Passage, { id, debut_s, fin_s, mots }: Phrase): PhraseVue[] {
	const bout_s = depart_s + duree_s * vitesse;
	if (fin_s <= depart_s || debut_s >= bout_s) return [];
	const milieu = (mot: MotDit) => (mot.debut_s + mot.fin_s) / 2;
	const gardes = mots.filter((mot) => depart_s <= milieu(mot) && milieu(mot) < bout_s);
	const [premier, dernier] = [gardes.at(0), gardes.at(-1)];
	if (premier === undefined || dernier === undefined) return [];
	const entendu = (t: number) => Math.max(depart_s, Math.min(bout_s, t));
	const auMontage = (t: number) => place_s + (entendu(t) - depart_s) / vitesse;
	const [de, a] = [premier === mots[0] ? debut_s : premier.debut_s, dernier === mots.at(-1) ? fin_s : dernier.fin_s];
	return [{
		media, id, debut_s: auMontage(de), fin_s: auMontage(a),
		ecrits: { rang: mots.indexOf(premier), nombre: gardes.length, debut_s: entendu(de), fin_s: entendu(a) },
		mots: gardes.map((mot) => ({ debut_s: auMontage(mot.debut_s), fin_s: auMontage(mot.fin_s), texte: mot.texte })),
	}];
}
