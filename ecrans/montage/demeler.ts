// Deux sons d'une piste qu'un plan retiré ou déplacé pousse l'un sur l'autre se séparent : sinon l'un cacherait l'autre, et on ne
// pourrait plus le prendre. Le même calcul que `crates/commandes/src/montages/demeler.rs`.
import { PISTES_MAX } from '../plateforme/contrat/bornes.ts';
import type { Id } from '../plateforme/contrat/Id.ts';
import type { Montage } from '../plateforme/contrat/Montage.ts';
import type { Partie } from '../plateforme/contrat/Partie.ts';
import type { PisteMontage } from '../plateforme/contrat/PisteMontage.ts';
import { finDe } from '../son/mixage.ts';
import { dureeMesuree } from './temps.ts';

/** Ceux qui se croisaient déjà dans `avant`, un fondu enchaîné par exemple, restent ensemble. À court de pistes, le son reste où il est. */
export function demeler(avant: Montage, apres: Montage): Montage {
	const mesuree = dureeMesuree(apres);
	// Un son joué jusqu'au bout de son fichier ne s'arrête pas pile sur une image : il mord un peu sur le suivant.
	const marge = 0.5 / apres.format.images_par_s;
	const fin = (son: Partie) => finDe(son, mesuree(son.morceau), Infinity);
	const croise = (a: Partie, b: Partie) => Math.min(fin(a), fin(b)) - Math.max(a.debut_s, b.debut_s) > marge;
	const anciens = new Map(avant.pistes.flatMap(({ parties }) => parties.map((son) => [son.id, son] as const)));
	const nouveau = (a: Partie, b: Partie) => {
		const [la, ici] = [anciens.get(a.id), anciens.get(b.id)];
		return croise(a, b) && !(la !== undefined && ici !== undefined && croise(la, ici));
	};
	const partis: { son: Partie; de: PisteMontage }[] = [];
	const pistes = apres.pistes.map((piste) => {
		// Le dernier garde sa place : c'est le son du plan parti qui s'en va, pas la suite de la voix.
		const restent = piste.parties.reduceRight<Partie[]>((gardes, son) => {
			if (!gardes.some((autre) => nouveau(son, autre))) return [son, ...gardes];
			partis.push({ son, de: piste });
			return gardes;
		}, []);
		return restent.length === piste.parties.length ? piste : { ...piste, parties: restent };
	});
	for (const { son, de } of partis) {
		const libre = pistes.findIndex(({ sorte, coupee, parties }) => sorte === de.sorte && coupee === de.coupee && !parties.some((autre) => croise(son, autre)));
		const neuve = libre === -1 && pistes.length < PISTES_MAX;
		if (neuve) pistes.push({ id: idNeuf(apres, pistes, son.id), sorte: de.sorte, coupee: de.coupee, parties: [son] });
		else { const la = libre === -1 ? pistes.findIndex(({ id }) => id === de.id) : libre; pistes[la] = { ...pistes[la], parties: [...pistes[la].parties, son] }; }
	}
	return partis.length === 0 ? apres : { ...apres, pistes };
}

/** Tiré de celui du son : la page et le moteur nomment la piste pareil. Un identifiant a 40 caractères au plus. */
function idNeuf({ plans, dessus, pistes: anciennes }: Montage, pistes: PisteMontage[], son: Id): Id {
	const pris = new Set([...plans, ...dessus, ...pistes, ...anciennes.flatMap(({ parties }) => parties)].map(({ id }) => id));
	let numero = 0;
	const nom = () => `${son.slice(0, 36)}-p${numero}`;
	while (pris.has(nom())) numero += 1;
	return nom();
}
